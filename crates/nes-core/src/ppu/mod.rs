mod bus;
mod core;

use crate::cartridge::Cartridge;
use crate::ppu::bus::Bus;
use crate::ppu::core::PpuCore;

pub struct Ppu {
    core: PpuCore,
    vram: [u8; 0x800],
}

impl Default for Ppu {
    fn default() -> Self {
        Self {
            core: PpuCore::default(),
            vram: [0; 0x800],
        }
    }
}

impl Ppu {
    pub fn tick(&mut self, cartridge: &mut Cartridge) {
        let mut bus = Bus::new(&mut self.vram, cartridge);
        self.core.tick(&mut bus);
    }

    pub fn read(&mut self, cartridge: &mut Cartridge, addr: u16) -> u8 {
        let mut bus = Bus::new(&mut self.vram, cartridge);
        self.core.read(&mut bus, addr)
    }

    pub fn write(&mut self, cartridge: &mut Cartridge, addr: u16, value: u8) {
        let mut bus = Bus::new(&mut self.vram, cartridge);
        self.core.write(&mut bus, addr, value);
    }

    pub fn take_nmi(&mut self) -> bool {
        self.core.take_nmi()
    }

    pub fn nmi_pending(&self) -> bool {
        self.core.nmi_pending
    }

    pub fn frame(&self) -> &[u8] {
        &self.core.frame.0
    }

    pub fn take_frame_ready(&mut self) -> bool {
        self.core.take_frame_ready()
    }
}
