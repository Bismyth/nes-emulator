mod data;
mod header;
mod mappers;

use data::CartridgeData;

use crate::cartridge::mappers::get_mapper;

pub struct Cartridge {
    mapper: Box<dyn mappers::Mapper>,
}

impl Cartridge {
    pub fn new(data: &[u8]) -> Result<Self, &'static str> {
        let data = CartridgeData::new(data)?;
        let m = get_mapper(data)?;
        Ok(Self { mapper: m })
    }

    pub fn cpu_read(&mut self, addr: u16) -> Option<u8> {
        self.mapper.cpu_read(addr)
    }

    pub fn cpu_write(&mut self, addr: u16, value: u8) {
        self.mapper.cpu_write(addr, value);
    }

    pub fn ppu_read(&mut self, addr: u16, vram: &mut [u8; 0x800]) -> Option<u8> {
        self.mapper.ppu_read(addr, vram)
    }

    pub fn ppu_write(&mut self, addr: u16, value: u8, vram: &mut [u8; 0x800]) {
        self.mapper.ppu_write(addr, value, vram);
    }

    pub fn clock_scanline(&mut self) {
        self.mapper.clock_scanline();
    }

    pub fn irq_pending(&self) -> bool {
        self.mapper.irq_pending()
    }
}
