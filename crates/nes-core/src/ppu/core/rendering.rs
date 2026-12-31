use super::PpuCore;
use super::address::VramAddr;
use super::registers::{Ctrl, Status};
use crate::ppu::bus::Bus;
use crate::{FRAME_HEIGHT, FRAME_WIDTH};

pub struct Frame(pub [u8; (FRAME_WIDTH * FRAME_HEIGHT) as usize]);

#[derive(Clone, Copy)]
pub struct BgTile {
    key: u16,
    low: u8,
    high: u8,
    group: u8,
}

impl Default for Frame {
    fn default() -> Self {
        Self([0; (FRAME_WIDTH * FRAME_HEIGHT) as usize])
    }
}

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

        let bg = if show_bg {
            self.background_entry(bus, x)
        } else {
            0
        };
        let sprite = if show_sprites {
            self.sprite_buf.0[x as usize]
        } else {
            None
        };

        if let Some((_, _, true)) = sprite
            && bg != 0
            && x != 255
        {
            self.status.insert(Status::SPRITE_ZERO_HIT);
        }

        let entry = match sprite {
            Some((e, behind, _)) if !behind || bg == 0 => e,
            _ => bg,
        };
        self.palette[entry as usize] & 0x3F
    }

    pub(crate) fn background_entry(&mut self, bus: &mut Bus, x: u16) -> u8 {
        let column = x % 8 + self.fine_x as u16;
        let mut addr = self.v;
        if column >= 8 {
            addr.incr_x();
        }

        let patterns: u16 = if self.ctrl.contains(Ctrl::BG_TABLE) {
            0x1000
        } else {
            0
        };

        let key = addr.0 | (patterns << 3);

        let tile = match self.bg_tile {
            Some(t) if t.key == key => t,
            _ => {
                let t = Self::fetch_bg_tile(bus, addr, patterns, key);
                self.bg_tile = Some(t);
                t
            }
        };

        let bit = 7 - column % 8;

        let pixel = ((tile.high >> bit) & 1) << 1 | ((tile.low >> bit) & 1);
        if pixel == 0 {
            0
        } else {
            tile.group * 4 + pixel
        }
    }

    fn fetch_bg_tile(bus: &mut Bus, addr: VramAddr, patterns: u16, key: u16) -> BgTile {
        let index = bus.read(0x2000 | (addr.0 & 0x0FFF)) as u16;
        let row = patterns + index * 16 + addr.get(VramAddr::FINE_Y);

        let coarse_x = addr.get(VramAddr::COARSE_X);
        let coarse_y = addr.get(VramAddr::COARSE_Y);
        let attr_addr = 0x23C0 | (addr.0 & 0x0C00) | (coarse_y / 4) << 3 | (coarse_x / 4);
        let shift = (coarse_y & 2) * 2 + (coarse_x & 2);

        BgTile {
            key,
            low: bus.read(row),
            high: bus.read(row + 8),
            group: (bus.read(attr_addr) >> shift) & 0x03,
        }
    }

    pub(crate) fn evaluate_sprites(&mut self, bus: &mut Bus, y: u16) {
        self.sprite_buf.0.fill(None);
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

            let (low, high) = (bus.read(addr), bus.read(addr + 8));
            for col in 0..8 {
                let Some(slot) = self.sprite_buf.0.get_mut(s[3] as usize + col) else {
                    break; // off the right edge
                };
                let bit = if attr & 0x40 != 0 { col } else { 7 - col };
                let pixel = ((high >> bit) & 1) << 1 | ((low >> bit) & 1);
                // earlier OAM entries win
                if pixel != 0 && slot.is_none() {
                    *slot = Some((0x10 + (attr & 3) * 4 + pixel, attr & 0x20 != 0, i == 0));
                }
            }
        }
    }
}
