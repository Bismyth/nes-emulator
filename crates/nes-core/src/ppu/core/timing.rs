use super::PpuCore;
use super::address::VramAddr;
use super::registers::{Ctrl, Status};
use crate::{FRAME_WIDTH, ppu::bus::Bus};

impl PpuCore {
    pub fn tick(&mut self, bus: &mut Bus) {
        for bit in 0..8 {
            if self.open_bus_decay[bit] != 0 {
                self.open_bus_decay[bit] -= 1;
                if self.open_bus_decay[bit] == 0 {
                    self.open_bus &= !(1 << bit);
                }
            }
        }

        match (self.scanline, self.dot) {
            (0..=239, 0) => self.evaluate_sprites(bus, self.scanline),
            (0..=239, 260) => bus.cartridge.clock_scanline(),
            (0..=239, 1..=256) => {
                let x = self.dot - 1;
                let index = (self.scanline * FRAME_WIDTH + x) as usize;
                self.frame.0[index] = self.pixel_colour(bus, x);
            }
            (241, 1) => {
                self.frame_ready = true;
                if !std::mem::take(&mut self.suppress_vblank) {
                    self.status.set(Status::VBLANK, true);
                    if self.ctrl.contains(Ctrl::NMI_ENABLE) {
                        self.nmi_pending = true;
                    }
                }
            }

            (261, 1) => self.status = Status::empty(),
            _ => {}
        }

        let rendering = self.mask & 0x18 != 0;
        let render_line = matches!(self.scanline, 0..=239 | 261);
        if rendering && render_line {
            if self.dot >= 8 && self.dot <= FRAME_WIDTH && self.dot.is_multiple_of(8) {
                self.v.incr_x();
            }
            if self.dot == FRAME_WIDTH {
                self.v.incr_y();
            }
            if self.dot == 257 {
                self.v
                    .copy_from(self.t, VramAddr::COARSE_X | VramAddr::NAMETABLE_X);
            }
            if self.scanline == 261 && self.dot >= 280 && self.dot <= 304 {
                self.v.copy_from(
                    self.t,
                    VramAddr::FINE_Y | VramAddr::COARSE_Y | VramAddr::NAMETABLE_Y,
                );
            }
        }

        self.incr_dot();
    }

    fn incr_dot(&mut self) {
        if self.odd_frame && self.skip_rendering && self.scanline == 261 && self.dot == 339 {
            self.dot += 1;
        }
        self.skip_rendering = self.mask & 0x18 != 0;

        self.dot += 1;
        if self.dot >= 341 {
            self.dot %= 341;
            self.scanline += 1;
            if self.scanline > 261 {
                self.scanline = 0;
                self.odd_frame = !self.odd_frame;
            }
        }
    }

    pub fn take_nmi(&mut self) -> bool {
        let result = self.nmi_pending;
        self.nmi_pending = false;
        result
    }

    pub fn take_frame_ready(&mut self) -> bool {
        let result = self.frame_ready;
        self.frame_ready = false;
        result
    }
}
