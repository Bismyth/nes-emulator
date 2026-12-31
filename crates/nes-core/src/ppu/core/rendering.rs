use super::PpuCore;
use super::address::VramAddr;
use super::registers::{Ctrl, Status};
use crate::ppu::bus::Bus;
use crate::{FRAME_HEIGHT, FRAME_WIDTH};

const SPRITE_PALETTE_MASK: u8 = 0x1F;
const SPRITE_BEHIND_BG: u8 = 0x20;
const SPRITE_ZERO: u8 = 0x40;

pub struct Frame(pub [u8; (FRAME_WIDTH * FRAME_HEIGHT) as usize]);

impl Default for Frame {
    fn default() -> Self {
        Self([0; (FRAME_WIDTH * FRAME_HEIGHT) as usize])
    }
}

const SPREAD: [u32; 256] = {
    let mut table = [0u32; 256];
    let mut byte = 0;
    while byte < 256 {
        let mut i = 0;
        while i < 8 {
            // the leftmost pixel (bit 7) goes in the lowest nibble
            table[byte] |= ((byte as u32 >> (7 - i)) & 1) << (i * 4);
            i += 1;
        }
        byte += 1;
    }
    table
};

pub(crate) fn palette_index(addr: u16) -> usize {
    let i = (addr & 0x1F) as usize;
    if i >= 0x10 && i.is_multiple_of(4) {
        i - 0x10
    } else {
        i
    }
}

impl PpuCore {
    pub(crate) fn pixel_colour(&mut self, bus: &mut Bus, x: u16) -> u8 {
        let show_bg = self.mask & 0x08 != 0 && (x >= 8 || self.mask & 0x02 != 0);
        let show_sprites = self.mask & 0x10 != 0 && (x >= 8 || self.mask & 0x04 != 0);

        if self.mask & 0x08 != 0 {
            self.update_bg(bus, x);
        }
        let bg = if show_bg {
            let shift = ((x & 7) + self.fine_x as u16) * 4;
            ((self.bg_pixels >> shift) & 0xF) as u8
        } else {
            0
        };
        let sprite = if show_sprites {
            self.sprite_buf.0[x as usize]
        } else {
            0
        };

        if sprite & SPRITE_ZERO != 0 && bg != 0 && x != 255 {
            self.status.insert(Status::SPRITE_ZERO_HIT);
        }

        let entry = if sprite != 0 && (sprite & SPRITE_BEHIND_BG == 0 || bg == 0) {
            sprite & SPRITE_PALETTE_MASK
        } else {
            bg
        };
        self.palette[entry as usize] & 0x3F
    }

    fn update_bg(&mut self, bus: &mut Bus, x: u16) {
        if x == 0 || self.bg_dirty {
            self.bg_pixels = (self.decode_tile(bus, self.v) as u64) << 32;
        } else if !x.is_multiple_of(8) {
            return;
        }

        let mut next = self.v;
        next.incr_x();

        let tile = self.decode_tile(bus, next) as u64;
        self.bg_pixels = (self.bg_pixels >> 32) | (tile << 32);
        self.bg_dirty = false;
    }

    fn decode_tile(&self, bus: &mut Bus, addr: VramAddr) -> u32 {
        let table = if self.ctrl.contains(Ctrl::BG_TABLE) {
            0x1000
        } else {
            0
        };
        let index = bus.read(0x2000 | (addr.0 & 0x0FFF)) as u16;
        let row = table + index * 16 + addr.get(VramAddr::FINE_Y);

        let coarse_x = addr.get(VramAddr::COARSE_X);
        let coarse_y = addr.get(VramAddr::COARSE_Y);
        let attr_addr = 0x23C0 | (addr.0 & 0x0C00) | (coarse_y / 4) << 3 | (coarse_x / 4);
        let shift = (coarse_y & 2) * 2 + (coarse_x & 2);

        let (low, high) = (bus.read(row), bus.read(row + 8));
        let group = (bus.read(attr_addr) >> shift) & 0x03;

        let pixels = SPREAD[low as usize] | (SPREAD[high as usize] << 1);
        let opaque = (pixels | (pixels >> 1)) & 0x1111_1111;
        pixels | (opaque * ((group as u32) << 2))
    }

    pub(crate) fn evaluate_sprites(&mut self, bus: &mut Bus, y: u16) {
        self.sprite_buf.0.fill(0);
        let tall = self.ctrl.contains(Ctrl::SPRITE_8X16);
        let height = if tall { 16 } else { 8 };

        for (i, s) in self.oam.0.as_chunks::<4>().0.iter().enumerate() {
            let mut row = y.wrapping_sub(s[0] as u16 + 1);
            if row >= height {
                continue;
            }

            let (tile, attr) = (s[1] as u16, s[2]);
            if attr & 0x80 != 0 {
                row = height - 1 - row;
            }

            let addr = if tall {
                (tile & 1) * 0x1000 + (tile & 0xFE) * 16 + (row / 8) * 16 + row % 8
            } else {
                let table = if self.ctrl.contains(Ctrl::SPRITE_TABLE) {
                    0x1000
                } else {
                    0
                };
                table + tile * 16 + row
            };

            let (mut low, mut high) = (bus.read(addr), bus.read(addr + 8));
            if attr & 0x40 == 0 {
                low = low.reverse_bits();
                high = high.reverse_bits();
            }
            let mut opaque = low | high;
            let flags = 0x10
                | ((attr & 3) << 2)
                | (attr & SPRITE_BEHIND_BG)
                | if i == 0 { SPRITE_ZERO } else { 0 };
            let slots = &mut self.sprite_buf.0[s[3] as usize..s[3] as usize + 8];
            while opaque != 0 {
                let col = opaque.trailing_zeros() as usize;
                opaque &= opaque - 1;
                if slots[col] == 0 {
                    let pixel = ((high >> col) & 1) << 1 | ((low >> col) & 1);
                    slots[col] = flags | pixel;
                }
            }
        }
    }
}
