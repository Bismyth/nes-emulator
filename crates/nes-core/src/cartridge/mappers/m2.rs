use super::mirror;
use crate::cartridge::CartridgeData;

use super::Mapper;

pub(crate) struct Mapper2 {
    data: CartridgeData,
    prg: u8,
}

impl Mapper for Mapper2 {
    fn cpu_read(&mut self, addr: u16) -> Option<u8> {
        match addr {
            0x6000..=0x7FFF => Some(self.data.prg_ram[(addr & 0x1FFF) as usize]),
            0x8000..=0xFFFF => Some(self.data.prg_rom[self.prg_offset(addr)]),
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
        self.prg = value;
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

impl Mapper2 {
    pub fn new(data: CartridgeData) -> Result<Self, &'static str> {
        if data.header.chr_rom_size > 1 {
            return Err("NROM: CHR ROM must be at most 8 KiB");
        }

        Ok(Self { data, prg: 0 })
    }

    fn prg_offset(&self, addr: u16) -> usize {
        let bank = (self.prg & 0xF) as usize;
        let last = (self.data.header.prg_rom_size - 1) as usize;

        let selected = if addr < 0xC000 { bank } else { last };
        (selected * 0x4000 + (addr & 0x3FFF) as usize) % self.data.prg_rom.len()
    }
}
