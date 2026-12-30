use super::PpuCore;
use super::registers::Ctrl;

#[derive(Clone, Copy, Default)]
pub struct VramAddr(pub u16);

impl VramAddr {
    pub const COARSE_X: u16 = 0x1F;
    pub const COARSE_Y: u16 = 0x3E0;
    pub const NAMETABLE_X: u16 = 0x400;
    pub const NAMETABLE_Y: u16 = 0x800;
    pub const FINE_Y: u16 = 0x7000;

    pub fn get(self, mask: u16) -> u16 {
        (self.0 & mask) >> mask.trailing_zeros()
    }

    pub fn set(&mut self, mask: u16, value: u16) {
        self.0 = (self.0 & !mask) | ((value << mask.trailing_zeros()) & mask);
    }

    pub fn copy_from(&mut self, other: Self, mask: u16) {
        self.0 = (self.0 & !mask) | (other.0 & mask);
    }

    pub fn incr_x(&mut self) {
        if self.get(VramAddr::COARSE_X) == 31 {
            self.set(VramAddr::COARSE_X, 0);
            self.0 ^= VramAddr::NAMETABLE_X;
        } else {
            self.0 += 1;
        }
    }

    pub fn incr_y(&mut self) {
        let fine_y = self.get(VramAddr::FINE_Y) + 1;

        self.set(VramAddr::FINE_Y, fine_y & 0x7);
        if fine_y & 8 != 0 {
            match self.get(VramAddr::COARSE_Y) {
                29 => {
                    self.set(VramAddr::COARSE_Y, 0);
                    self.0 ^= VramAddr::NAMETABLE_Y;
                }
                31 => self.set(VramAddr::COARSE_Y, 0),
                y => self.set(VramAddr::COARSE_Y, y + 1),
            }
        }
    }
}

impl PpuCore {
    pub(crate) fn increment_address(&mut self) {
        let step = if self.ctrl.contains(Ctrl::INCREMENT_32) {
            32
        } else {
            1
        };

        self.v.0 = (self.v.0 + step) & 0x7FFF;
    }
}
