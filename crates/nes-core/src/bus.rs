use crate::apu::Apu;
use crate::cartridge::Cartridge;
use crate::controller::Controller;
use crate::ppu::Ppu;
use mos6502::Bus;

#[derive(Default)]
pub(crate) struct DataBus {
    internal: u8,
    external: u8,
}

pub(crate) struct CpuBus<'a> {
    ram: &'a mut [u8; 0x800],
    cartridge: &'a mut Cartridge,
    ppu: &'a mut Ppu,
    controller: &'a mut Controller,
    apu: &'a mut Apu,
    data_bus: &'a mut DataBus,
    oam_dma_page: &'a mut Option<u8>,
}

enum DmcDma {
    Dummy(u16),
    Get(u16),
}

struct DmaRead {
    source: u8,
    bus: u8,
}

impl<'a> CpuBus<'a> {
    pub(crate) fn new(
        ram: &'a mut [u8; 0x800],
        cartridge: &'a mut Cartridge,
        ppu: &'a mut Ppu,
        controller: &'a mut Controller,
        apu: &'a mut Apu,
        data_bus: &'a mut DataBus,
        oam_dma_page: &'a mut Option<u8>,
    ) -> Self {
        Self {
            ram,
            cartridge,
            ppu,
            controller,
            apu,
            data_bus,
            oam_dma_page,
        }
    }

    fn start_cycle(&mut self) {
        if !self.apu.get_cycle() {
            self.controller.tick_strobe();
        }
        self.apu.tick();
        for _ in 0..2 {
            self.ppu.tick(self.cartridge);
        }
    }

    fn end_cycle(&mut self) {
        self.ppu.tick(self.cartridge);
    }

    fn read_cycle(&mut self, addr: u16) -> u8 {
        self.start_cycle();
        let value = self.read_data(addr);
        self.end_cycle();
        value
    }

    fn read_data(&mut self, addr: u16) -> u8 {
        let value = match addr {
            0x0000..=0x1FFF => self.ram[(addr & 0x07FF) as usize],
            0x2000..=0x3FFF => {
                let target = addr & 0x0007;
                self.ppu.read(self.cartridge, target)
            }
            0x4015 => {
                let value = (self.apu.read_status() & 0xDF) | (self.data_bus.internal & 0x20);
                self.data_bus.internal = value;
                return value;
            }
            0x4016 => (self.data_bus.external & 0xE0) | self.controller.read(),
            0x4017 => self.data_bus.external & 0xE0,
            0x5000..=0xFFFF => self
                .cartridge
                .cpu_read(addr)
                .unwrap_or(self.data_bus.external),
            _ => self.data_bus.external,
        };
        self.data_bus.external = value;
        self.data_bus.internal = value;
        value
    }

    fn read_dma_cycle(&mut self, cpu_addr: u16, dma_addr: u16) -> DmaRead {
        self.start_cycle();

        let external = match dma_addr {
            0x0000..=0x1FFF => Some(self.ram[(dma_addr & 0x07FF) as usize]),
            0x2000..=0x3FFF => Some(self.ppu.read(self.cartridge, dma_addr & 7)),
            0x5000..=0xFFFF => self.cartridge.cpu_read(dma_addr),
            _ => None,
        };
        // The DMA transfers on the external bus without clocking the CPU's internal latch.
        let source = external.unwrap_or(self.data_bus.external);
        if external.is_some() {
            self.data_bus.external = source;
        }

        let bus = if (0x4000..=0x401F).contains(&cpu_addr) {
            match 0x4000 | (dma_addr & 0x1F) {
                0x4015 => (self.apu.read_status() & 0xDF) | (self.data_bus.external & 0x20),
                reg @ (0x4016 | 0x4017) => {
                    let internal = (self.data_bus.external & 0xE0)
                        | if reg == 0x4016 {
                            self.controller.read()
                        } else {
                            0
                        };
                    self.data_bus.external = internal;
                    external.unwrap_or(internal)
                }
                _ => source,
            }
        } else {
            source
        };

        self.end_cycle();
        DmaRead { source, bus }
    }

    fn read_cpu(&mut self, addr: u16) -> (u8, bool) {
        // Almost every read has no DMA to service, so skip the DMA state machine.
        if self.oam_dma_page.is_none()
            && !self.apu.aborted_dma()
            && self.apu.get_address().is_none()
        {
            return (self.read_cycle(addr), false);
        }
        self.read_cpu_dma(addr)
    }

    fn read_cpu_dma(&mut self, addr: u16) -> (u8, bool) {
        let mut halted = false;
        let mut oam = self.oam_dma_page.take().map(|page| (page, 0u16, None));
        let mut oam_halt = oam.is_some();
        let mut dmc = None;

        loop {
            if self.apu.aborted_dma() {
                self.apu.clear_aborted_dma();
                halted = true;
                if oam.is_none() {
                    self.read_cycle(addr);
                    continue;
                }
            }
            let request = if dmc.is_none() {
                self.apu.get_address()
            } else {
                None
            };
            let dmc_halt = request.is_some();
            if let Some(address) = request {
                dmc = Some(DmcDma::Dummy(address));
            }
            if oam.is_none() && dmc.is_none() {
                break;
            }
            halted = true;
            let get = self.apu.get_cycle();

            if oam_halt || (dmc_halt && oam.is_none()) {
                self.read_cycle(addr);
                oam_halt = false;
                continue;
            }

            if let Some(DmcDma::Get(dma_addr)) = dmc
                && get
            {
                let value = self.read_dma_cycle(addr, dma_addr);
                self.apu.receive_byte(value.source);
                dmc = None;
                continue;
            }

            if !dmc_halt && let Some(DmcDma::Dummy(dma_addr)) = dmc {
                dmc = Some(DmcDma::Get(dma_addr));
            }

            match oam.as_mut() {
                Some((page, index, byte)) if get && byte.is_none() => {
                    let dma_addr = (u16::from(*page) << 8) | *index;
                    *byte = Some(self.read_dma_cycle(addr, dma_addr).bus);
                }
                Some((_, index, byte)) if !get && byte.is_some() => {
                    let value = byte.take().expect("OAM byte was checked");
                    self.write_cycle(0x2004, value);
                    *index += 1;
                    if *index == 256 {
                        oam = None;
                    }
                }
                _ => {
                    self.read_cycle(addr);
                }
            }
        }
        (self.read_cycle(addr), halted)
    }

    fn write_cycle(&mut self, addr: u16, value: u8) {
        self.start_cycle();
        self.data_bus.external = value;

        match addr {
            0x0000..=0x1FFF => self.ram[(addr & 0x07FF) as usize] = value,
            0x2000..=0x3FFF => {
                let target = addr & 0x0007;
                self.ppu.write(self.cartridge, target, value);
            }
            0x4000..=0x4013 | 0x4015 | 0x4017 => self.apu.write(addr, value),
            0x4014 => *self.oam_dma_page = Some(value),

            0x4016 => self.controller.write(value),
            0x5000..=0xFFFF => {
                self.cartridge.cpu_write(addr, value);
            }
            _ => {}
        }
        self.end_cycle();
    }
}

impl Bus for CpuBus<'_> {
    fn read(&mut self, addr: u16) -> u8 {
        self.read_cpu(addr).0
    }

    fn read_with_halt(&mut self, addr: u16) -> (u8, bool) {
        self.read_cpu(addr)
    }

    fn write(&mut self, addr: u16, value: u8) {
        self.apu.clear_aborted_dma();
        self.data_bus.internal = value;
        self.write_cycle(addr, value);
    }

    fn nmi_sample(&self) -> bool {
        self.ppu.nmi_pending()
    }

    fn acknowledge_nmi(&mut self) {
        self.ppu.take_nmi();
    }

    fn irq_sample(&self) -> bool {
        self.apu.irq() || self.cartridge.irq_pending()
    }
}
