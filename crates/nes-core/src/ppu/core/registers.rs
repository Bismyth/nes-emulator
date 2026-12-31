use super::PpuCore;
use super::address::VramAddr;
use super::rendering::palette_index;
use crate::ppu::bus::Bus;
use bitflags::bitflags;

bitflags! {
    #[derive(Clone, Copy, Default)]
    pub struct Ctrl: u8 {
        const NAMETABLE_X     = 1 << 0;
        const NAMETABLE_Y     = 1 << 1;
        const INCREMENT_32    = 1 << 2;
        const SPRITE_TABLE    = 1 << 3;
        const BG_TABLE        = 1 << 4;
        const SPRITE_8X16     = 1 << 5;
        const MASTER_SLAVE    = 1 << 6;
        const NMI_ENABLE      = 1 << 7;
    }
    #[derive(Clone, Copy, Default)]
     pub struct Status: u8 {
        const SPRITE_OVERFLOW = 1 << 5;
        const SPRITE_ZERO_HIT = 1 << 6;
        const VBLANK          = 1 << 7;
    }
}

impl PpuCore {
    fn open_bus(&self) -> u8 {
        let mut value = self.open_bus;
        for bit in 0..8 {
            if self.clock >= self.open_bus_expiry[bit] {
                value &= !(1 << bit);
            }
        }
        value
    }

    fn update_open_bus(&mut self, value: u8, mask: u8) {
        for bit in 0..8 {
            let selected = mask & (1 << bit) != 0;
            if selected {
                if value & (1 << bit) != 0 {
                    self.open_bus |= 1 << bit;
                    self.open_bus_expiry[bit] = self.clock + 30 * 341 * 262;
                } else {
                    self.open_bus &= !(1 << bit);
                }
            }
        }
    }

    pub fn read(&mut self, bus: &mut Bus, addr: u16) -> u8 {
        match addr {
            2 => {
                let result = (self.status.bits() & 0xE0) | (self.open_bus() & 0x1F);
                self.update_open_bus(result, 0xE0);
                self.status.remove(Status::VBLANK);
                self.write_toggle = false;
                if self.scanline == 241 && self.dot == 1 {
                    self.suppress_vblank = true;
                }
                if self.scanline == 241 && (2..=3).contains(&self.dot) {
                    self.nmi_pending = false;
                }
                result
            }
            4 => {
                let value = self.oam.0[self.oam_addr as usize];
                let result = if self.oam_addr & 3 == 2 {
                    value & 0xE3
                } else {
                    value
                };
                self.update_open_bus(result, 0xFF);
                result
            }
            7 => {
                let addr = self.v.0 & 0x3FFF;
                let fetched = bus.read(addr);
                let result = if addr >= 0x3F00 {
                    let palette = self.palette[palette_index(addr)];
                    let palette = if self.mask & 1 != 0 {
                        palette & 0x30
                    } else {
                        palette
                    };
                    (self.open_bus() & 0xC0) | palette
                } else {
                    self.read_buffer
                };
                self.read_buffer = fetched;
                self.increment_address();
                self.update_open_bus(result, 0xFF);
                self.bg_dirty = true;
                result
            }
            _ => self.open_bus(),
        }
    }

    pub fn write(&mut self, bus: &mut Bus, addr: u16, value: u8) {
        self.update_open_bus(value, 0xFF);
        self.bg_dirty = true;
        match addr {
            0 => {
                let was_enabled = self.ctrl.contains(Ctrl::NMI_ENABLE);
                self.ctrl = Ctrl::from_bits_retain(value);
                if !self.ctrl.contains(Ctrl::NMI_ENABLE)
                    && self.scanline == 241
                    && (2..=3).contains(&self.dot)
                {
                    self.nmi_pending = false;
                }
                if !was_enabled
                    && self.ctrl.contains(Ctrl::NMI_ENABLE)
                    && self.status.contains(Status::VBLANK)
                    && (self.scanline, self.dot) != (261, 1)
                {
                    self.nmi_pending = true;
                }
                self.t.set(
                    VramAddr::NAMETABLE_X | VramAddr::NAMETABLE_Y,
                    (value & 3) as u16,
                );
            }
            1 => self.mask = value,
            3 => self.oam_addr = value,
            4 => {
                self.oam.0[self.oam_addr as usize] = value;
                self.oam_addr = self.oam_addr.wrapping_add(1);
            }
            5 => {
                if self.write_toggle {
                    self.t.set(VramAddr::COARSE_Y, (value >> 3) as u16);
                    self.t.set(VramAddr::FINE_Y, (value & 7) as u16);
                } else {
                    self.t.set(VramAddr::COARSE_X, (value >> 3) as u16);
                    self.fine_x = value & 7
                }
                self.write_toggle = !self.write_toggle;
            }
            6 => {
                if self.write_toggle {
                    self.t.set(0xFF, value as u16);
                    self.v.0 = self.t.0;
                } else {
                    self.t.set(0x7F00, (value & 0x3F) as u16);
                }
                self.write_toggle = !self.write_toggle;
            }
            7 => {
                let addr = self.v.0 & 0x3FFF;
                if addr >= 0x3F00 {
                    let index = palette_index(addr);
                    if self.mask & 1 != 0 {
                        self.palette[index] = (self.palette[index] & 0x0F) | (value & 0x30);
                    } else {
                        self.palette[index] = value & 0x3F;
                    }
                } else {
                    bus.write(addr, value);
                }

                self.increment_address();
            }
            _ => {}
        }
    }
}
