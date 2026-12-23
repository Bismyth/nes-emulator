use crate::cartridge::Cartridge;
use crate::ppu::Ppu;
use mos6502::Bus;

pub(crate) struct PpuBus<'a> {
    vram: &'a mut [u8; 0x800],
    cartridge: &'a mut Cartridge,
}

pub(crate) struct CpuBus<'a> {
    ram: &'a mut [u8; 0x800],
    cartridge: &'a mut Cartridge,
    ppu: &'a mut Ppu,
    vram: &'a mut [u8; 0x800],
}

impl<'a> CpuBus<'a> {
    pub(crate) fn new(
        ram: &'a mut [u8; 0x800],
        cartridge: &'a mut Cartridge,
        ppu: &'a mut Ppu,
        vram: &'a mut [u8; 0x800],
    ) -> Self {
        Self {
            ram,
            cartridge,
            ppu,
            vram,
        }
    }

    fn tick(&mut self) {
        let mut ppu_bus = PpuBus {
            cartridge: self.cartridge,
            vram: self.vram,
        };

        for _ in 0..3 {
            self.ppu.tick(&mut ppu_bus);
        }
    }
}

impl Bus for CpuBus<'_> {
    fn read(&mut self, addr: u16) -> u8 {
        self.tick();
        match addr {
            0x0000..=0x1FFF => self.ram[(addr & 0x07FF) as usize],
            0x2000..=0x3FFF => {
                let target = addr & 0x0007;
                self.ppu.read(target)
            }
            0x8000..=0xFFFF => self.cartridge.cpu_read(addr),
            _ => 0,
        }
    }

    fn write(&mut self, addr: u16, value: u8) {
        self.tick();

        match addr {
            0x000..=0x1FFF => self.ram[(addr & 0x07FF) as usize] = value,
            0x2000..=0x3FFF => {
                let target = addr & 0x0007;
                self.ppu.write(target, value);
            }
            0x8000..=0xFFFF => {
                self.cartridge.cpu_write(addr, value);
            }
            _ => {}
        }
    }
}

impl<'a> PpuBus<'a> {
    pub fn read(&mut self, addr: u16) -> u8 {
        self.cartridge.ppu_read(addr, self.vram)
    }

    pub fn write(&mut self, addr: u16, value: u8) {
        self.cartridge.ppu_write(addr, value);
    }
}
