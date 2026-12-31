use super::mirror;
use crate::cartridge::CartridgeData;

use super::Mapper;

pub(crate) struct Mapper0 {
    data: CartridgeData,
    prg_rom_mask: usize,
}

impl Mapper for Mapper0 {
    fn cpu_read(&mut self, addr: u16) -> Option<u8> {
        match addr {
            0x6000..=0x7FFF => Some(self.data.prg_ram[(addr & 0x1FFF) as usize]),
            0x8000..=0xFFFF => {
                let offset = (addr - 0x8000) as usize;
                Some(self.data.prg_rom[offset & self.prg_rom_mask])
            }
            _ => None,
        }
    }

    fn cpu_write(&mut self, addr: u16, value: u8) {
        if (0x6000..=0x7FFF).contains(&addr) {
            self.data.prg_ram[(addr & 0x1FFF) as usize] = value;
        }
    }

    fn ppu_read(&mut self, addr: u16, vram: &mut [u8; 0x800]) -> Option<u8> {
        match addr {
            0x0000..=0x1FFF => Some(self.data.chr[addr as usize]),
            _ => Some(vram[mirror(addr, &self.data.header)]),
        }
    }

    fn ppu_write(&mut self, addr: u16, value: u8, vram: &mut [u8; 0x800]) {
        match addr {
            0x0000..=0x1FFF => {
                if self.data.chr_is_ram {
                    self.data.chr[addr as usize] = value;
                }
            }
            _ => vram[mirror(addr, &self.data.header)] = value,
        }
    }
}

impl Mapper0 {
    pub fn new(data: CartridgeData) -> Result<Self, &'static str> {
        if !matches!(data.header.prg_rom_size, 1 | 2) {
            return Err("NROM: PRG ROM must be 16 KiB or 32 KiB");
        }
        if data.header.chr_rom_size > 1 {
            return Err("NROM: CHR ROM must be at most 8 KiB");
        }

        let prg_rom_mask = data.prg_rom.len() - 1;
        Ok(Self { data, prg_rom_mask })
    }
}
