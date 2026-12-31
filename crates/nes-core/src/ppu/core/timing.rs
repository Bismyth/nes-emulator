use super::PpuCore;
use super::address::VramAddr;
use super::registers::{Ctrl, Status};
use crate::{FRAME_HEIGHT, FRAME_WIDTH, ppu::bus::Bus};

const WIDTH: u32 = FRAME_WIDTH as u32;
const HEIGHT: u32 = FRAME_HEIGHT as u32;

impl PpuCore {
    pub fn tick(&mut self, bus: &mut Bus) {
        self.clock += 1;

        // Visible lines are by far the most common, so test for them first.
        if self.scanline < HEIGHT {
            match self.dot {
                1..=WIDTH => {
                    let x = self.dot - 1;
                    let index = (self.scanline * WIDTH + x) as usize;
                    self.frame.0[index] = self.pixel_colour(bus, x as u16);
                }
                0 => self.evaluate_sprites(bus, self.scanline as u16),
                260 => bus.cartridge.clock_scanline(),
                _ => {}
            }
            if self.rendering_enabled() {
                self.update_scroll();
            }
        } else if self.scanline == 261 {
            if self.dot == 1 {
                self.status = Status::empty();
            }
            if self.rendering_enabled() {
                self.update_scroll();
                if (280..=304).contains(&self.dot) {
                    self.v.copy_from(
                        self.t,
                        VramAddr::FINE_Y | VramAddr::COARSE_Y | VramAddr::NAMETABLE_Y,
                    );
                }
            }
        } else if self.scanline == 241 && self.dot == 1 {
            self.start_vblank();
        }

        self.incr_dot();
    }

    fn rendering_enabled(&self) -> bool {
        self.mask & 0x18 != 0
    }

    fn update_scroll(&mut self) {
        if self.dot <= WIDTH {
            if self.dot >= 8 && self.dot.is_multiple_of(8) {
                self.v.incr_x();
                if self.dot == WIDTH {
                    self.v.incr_y();
                }
            }
        } else if self.dot == 257 {
            self.v
                .copy_from(self.t, VramAddr::COARSE_X | VramAddr::NAMETABLE_X);
        }
    }

    fn start_vblank(&mut self) {
        self.frame_ready = true;
        if !std::mem::take(&mut self.suppress_vblank) {
            self.status.set(Status::VBLANK, true);
            if self.ctrl.contains(Ctrl::NMI_ENABLE) {
                self.nmi_pending = true;
            }
        }
    }

    fn incr_dot(&mut self) {
        if self.dot < 338 {
            self.dot += 1;
            return;
        }

        if self.dot == 338 {
            self.skip_rendering = self.rendering_enabled();
        } else if self.dot == 339 && self.scanline == 261 && self.odd_frame && self.skip_rendering {
            self.dot += 1;
        }

        self.dot += 1;
        if self.dot >= 341 {
            self.dot -= 341;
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
