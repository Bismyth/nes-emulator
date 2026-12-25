use crate::cartridge::CartridgeData;

use super::Mapper;

pub(crate) struct Mapper4 {
    data: CartridgeData,
    bank_select: u8,
    banks: [u8; 8],
    horizontal: bool,

    irq_latch: u8,
    irq_counter: u8,
    irq_reload: bool,
    irq_enabled: bool,
    irq_pending: bool,
}

impl Mapper for Mapper4 {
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

        // Registers are picked by address range and even/odd
        match (addr & 0xE000, addr & 1) {
            (0x8000, 0) => self.bank_select = value,
            (0x8000, _) => self.banks[(self.bank_select & 0x07) as usize] = value,
            (0xA000, 0) => self.horizontal = value & 1 != 0,
            (0xA000, _) => {} // PRG RAM protect, not emulated
            (0xC000, 0) => self.irq_latch = value,
            (0xC000, _) => {
                self.irq_counter = 0;
                self.irq_reload = true;
            }
            (0xE000, 0) => {
                self.irq_enabled = false;
                self.irq_pending = false;
            }
            _ => self.irq_enabled = true,
        }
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

    fn clock_scanline(&mut self) {
        if self.irq_counter == 0 || self.irq_reload {
            self.irq_counter = self.irq_latch;
            self.irq_reload = false;
        } else {
            self.irq_counter -= 1;
        }

        if self.irq_counter == 0 && self.irq_enabled {
            self.irq_pending = true;
        }
    }

    fn irq_pending(&self) -> bool {
        self.irq_pending
    }
}

impl Mapper4 {
    pub fn new(data: CartridgeData) -> Result<Self, &'static str> {
        Ok(Self {
            data,
            bank_select: 0,
            banks: [0; 8],
            horizontal: false,
            irq_latch: 0,
            irq_counter: 0,
            irq_reload: false,
            irq_enabled: false,
            irq_pending: false,
        })
    }

    fn prg_offset(&self, addr: u16) -> usize {
        let count = self.data.prg_rom.len() / 0x2000;
        let swap = self.bank_select & 0x40 != 0;
        let r6 = self.banks[6] as usize;
        let r7 = self.banks[7] as usize;

        let bank = match (addr & 0xE000, swap) {
            (0x8000, false) | (0xC000, true) => r6,
            (0x8000, true) | (0xC000, false) => count - 2,
            (0xA000, _) => r7,
            _ => count - 1,
        };
        (bank % count) * 0x2000 + (addr & 0x1FFF) as usize
    }

    fn chr_offset(&self, addr: u16) -> usize {
        // Bit 7 swaps the two 4KB halves
        let addr_x = if self.bank_select & 0x80 != 0 {
            addr ^ 0x1000
        } else {
            addr
        };
        let slot = (addr_x / 0x400) as usize;

        let bank = match slot {
            0..=3 => (self.banks[slot / 2] as usize & !1) | (slot & 1),
            _ => self.banks[slot - 2] as usize,
        };
        (bank * 0x400 + (addr & 0x03FF) as usize) % self.data.chr.len()
    }

    fn nametable_index(&self, addr: u16) -> usize {
        let table = ((addr >> 10) & 0x03) as usize;
        let page = if self.horizontal {
            table >> 1
        } else {
            table & 1
        };
        page * 0x400 + (addr & 0x03FF) as usize
    }
}
