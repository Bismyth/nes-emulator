use crate::cartridge::Cartridge;

pub(crate) struct Bus<'a> {
    pub vram: &'a mut [u8; 0x800],
    pub cartridge: &'a mut Cartridge,
}

impl<'a> Bus<'a> {
    pub fn new(vram: &'a mut [u8; 0x800], cartridge: &'a mut Cartridge) -> Self {
        Self { vram, cartridge }
    }

    pub fn read(&mut self, addr: u16) -> u8 {
        self.cartridge.ppu_read(addr, self.vram).unwrap_or_default()
    }

    pub fn write(&mut self, addr: u16, value: u8) {
        self.cartridge.ppu_write(addr, value, self.vram);
    }
}
