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
}

impl<'a> CpuBus<'a> {
    pub(crate) fn new(
        ram: &'a mut [u8; 0x800],
        cartridge: &'a mut Cartridge,
        ppu: &'a mut Ppu,
        controller: &'a mut Controller,
        apu: &'a mut Apu,
    ) -> Self {
        Self {
            ram,
            cartridge,
            ppu,
            controller,
            apu,
        }
    }

    fn tick(&mut self) {
        self.apu.tick();
        for _ in 0..3 {
            self.ppu.tick(self.cartridge);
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
                self.ppu.read(self.cartridge, target)
            }
            0x4016 => self.controller.read(),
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
                self.ppu.write(self.cartridge, target, value);
            }
            0x4000..=0x400F | 0x4015 => self.apu.write(addr, value),
            0x4014 => {
                let page = (value as u16) << 8;
                self.tick();
                for i in 0..=255 {
                    let byte = self.read(page | i);
                    self.tick();
                    self.ppu.write(self.cartridge, 4, byte);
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
