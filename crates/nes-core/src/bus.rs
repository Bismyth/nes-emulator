use crate::apu::Apu;
use crate::cartridge::Cartridge;
use crate::controller::Controller;
use crate::ppu::Ppu;
use mos6502::Bus;

pub(crate) struct CpuBus<'a> {
    ram: &'a mut [u8; 0x800],
    cartridge: &'a mut Cartridge,
    ppu: &'a mut Ppu,
    controller: &'a mut Controller,
    apu: &'a mut Apu,
    open_bus: &'a mut u8,
}

impl<'a> CpuBus<'a> {
    pub(crate) fn new(
        ram: &'a mut [u8; 0x800],
        cartridge: &'a mut Cartridge,
        ppu: &'a mut Ppu,
        controller: &'a mut Controller,
        apu: &'a mut Apu,
        open_bus: &'a mut u8,
    ) -> Self {
        Self {
            ram,
            cartridge,
            ppu,
            controller,
            apu,
            open_bus,
        }
    }

    fn tick(&mut self) {
        self.apu.tick();
        for _ in 0..3 {
            self.ppu.tick(self.cartridge);
        }
    }

    fn read_cycle(&mut self, addr: u16) -> u8 {
        self.tick();
        let value = match addr {
            0x0000..=0x1FFF => self.ram[(addr & 0x07FF) as usize],
            0x2000..=0x3FFF => {
                let target = addr & 0x0007;
                self.ppu.read(self.cartridge, target)
            }
            0x4015 => return (self.apu.read_status() & 0xDF) | (*self.open_bus & 0x20),
            0x4016 => (*self.open_bus & 0xE0) | self.controller.read(),
            0x4017 => *self.open_bus & 0xE0,
            0x5000..=0xFFFF => self.cartridge.cpu_read(addr).unwrap_or(*self.open_bus),
            _ => *self.open_bus,
        };
        *self.open_bus = value;
        value
    }

    fn read_cpu(&mut self, addr: u16) -> (u8, bool) {
        let mut halted = false;
        if let Some(dma_addr) = self.apu.get_address() {
            halted = true;
            self.read_cycle(addr);
            self.read_cycle(addr);
            if !self.apu.get_cycle() {
                self.read_cycle(addr);
            }
            let value = self.read_cycle(dma_addr);
            self.apu.receive_byte(value);
        }
        (self.read_cycle(addr), halted)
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
        self.tick();
        *self.open_bus = value;

        match addr {
            0x0000..=0x1FFF => self.ram[(addr & 0x07FF) as usize] = value,
            0x2000..=0x3FFF => {
                let target = addr & 0x0007;
                self.ppu.write(self.cartridge, target, value);
            }
            0x4000..=0x4013 | 0x4015 | 0x4017 => self.apu.write(addr, value),
            0x4014 => {
                let page = (value as u16) << 8;
                self.tick();
                for i in 0..=255 {
                    let byte = self.read(page | i);
                    self.write(0x2004, byte);
                }
            }

            0x4016 => self.controller.write(value),
            0x5000..=0xFFFF => {
                self.cartridge.cpu_write(addr, value);
            }
            _ => {}
        }
    }
}
