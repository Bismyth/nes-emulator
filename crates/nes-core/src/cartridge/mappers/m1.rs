use crate::cartridge::CartridgeData;

use super::Mapper;

pub(crate) struct Mapper1 {
    data: CartridgeData,
    shift: u8,
    size: u8,

    control: u8,
    chr0: u8,
    chr1: u8,
    prg: u8,
}

impl Mapper1 {
    fn prg_offset(&self, addr: u16) -> usize {
        let bank = (self.prg & 0x0F) as usize;
        let last = (self.data.header.prg_rom_size - 1) as usize;
        let (low, high) = match (self.control >> 2) & 0x03 {
            0 | 1 => (bank & !1, bank | 1),
            2 => (0, bank),
            _ => (bank, last),
        };
        let selected = if addr < 0xC000 { low } else { high };
        (selected * 0x4000 + (addr & 0x3FFF) as usize) % self.data.prg_rom.len()
    }

    fn chr_offset(&self, addr: u16) -> usize {
        let high = addr >= 0x1000;
        let bank = if self.control & 0x10 == 0 {
            self.chr0 & 0x1E | high as u8
        } else if high {
            self.chr1
        } else {
            self.chr0
        };

        (bank as usize * 0x1000 + (addr & 0x0FFF) as usize) % self.data.chr.len()
    }

    fn nametable_index(&self, addr: u16) -> usize {
        let table = ((addr >> 10) & 0x03) as usize;
        let page = match self.control & 0x03 {
            0 => 0,
            1 => 1,
            2 => table & 1,
            _ => table >> 1,
        };
        page * 0x400 + (addr & 0x03FF) as usize
    }
}

impl Mapper for Mapper1 {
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
            return;
        }
        if addr < 0x8000 {
            return;
        }

        if (value & 0x80) != 0 {
            self.shift = 0;
            self.size = 0;
            self.control |= 0x0C;
            return;
        }

        self.shift |= (value & 1) << self.size;
        self.size += 1;
        if self.size < 5 {
            return;
        }

        match addr {
            0x8000..=0x9FFF => self.control = self.shift,
            0xA000..=0xBFFF => self.chr0 = self.shift,
            0xC000..=0xDFFF => self.chr1 = self.shift,
            0xE000..=0xFFFF => self.prg = self.shift,
            _ => {}
        }
        self.shift = 0;
        self.size = 0;
    }

    fn ppu_read(&mut self, addr: u16, vram: &mut [u8; 0x800]) -> Option<u8> {
        match addr {
            0x0000..=0x1FFF => Some(self.data.chr[self.chr_offset(addr)]),
            _ => Some(vram[self.nametable_index(addr)]),
        }
    }

    fn ppu_write(&mut self, addr: u16, value: u8, vram: &mut [u8; 0x800]) {
        match addr {
            0x0000..=0x1FFF => {
                if self.data.chr_is_ram {
                    let offset = self.chr_offset(addr);
                    self.data.chr[offset] = value;
                }
            }
            _ => vram[self.nametable_index(addr)] = value,
        }
    }
}

impl Mapper1 {
    pub fn new(data: CartridgeData) -> Result<Self, &'static str> {
        Ok(Self {
            data,
            shift: 0,
            size: 0,
            control: 0x0C,
            chr0: 0,
            chr1: 0,
            prg: 0,
        })
    }
}
