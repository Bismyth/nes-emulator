use super::mirror;
use crate::cartridge::CartridgeData;

use super::Mapper;

pub(crate) struct Mapper3 {
    data: CartridgeData,
    chr: u8,
}

impl Mapper for Mapper3 {
    fn cpu_read(&mut self, addr: u16) -> Option<u8> {
        match addr {
            0x6000..=0x7FFF => Some(self.data.prg_ram[(addr & 0x1FFF) as usize]),
            0x8000..=0xFFFF => {
                let offset = (addr - 0x8000) as usize;
                Some(self.data.prg_rom[offset % self.data.prg_rom.len()])
            }
            _ => None,
        }
    }

    fn cpu_write(&mut self, addr: u16, value: u8) {
        if (0x6000..=0x7FFF).contains(&addr) {
            self.data.prg_ram[(addr & 0x1FFF) as usize] = value;
        }
        if addr < 0x8000 {
            return;
        }
        self.chr = value;
    }

    fn ppu_read(&mut self, addr: u16, vram: &mut [u8; 0x800]) -> Option<u8> {
        match addr {
            0x0000..=0x1FFF => Some(self.data.chr[self.chr_offset(addr)]),
            _ => Some(vram[mirror(addr, &self.data.header)]),
        }
    }

    fn ppu_write(&mut self, addr: u16, value: u8, vram: &mut [u8; 0x800]) {
        match addr {
            0x0000..=0x1FFF => {
                if self.data.chr_is_ram {
                    self.data.chr[self.chr_offset(addr)] = value;
                }
            }
            _ => vram[mirror(addr, &self.data.header)] = value,
        }
    }
}

impl Mapper3 {
    pub fn new(data: CartridgeData) -> Result<Self, &'static str> {
        Ok(Self { data, chr: 0 })
    }

    fn chr_offset(&self, addr: u16) -> usize {
        let bank = self.chr as usize;

        (bank * 0x2000 + (addr & 0x1FFF) as usize) % self.data.chr.len()
    }
}
