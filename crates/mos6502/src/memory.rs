use crate::cpu::STACK_BASE;

use super::{Bus, Cpu};

impl Cpu {
    pub(crate) fn fetch_u8(&mut self, bus: &mut impl Bus) -> u8 {
        let value = self.read(bus, self.pc);
        self.pc = self.pc.wrapping_add(1);
        value
    }

    pub(crate) fn fetch_u16(&mut self, bus: &mut impl Bus) -> u16 {
        let lo = self.fetch_u8(bus);
        let hi = self.fetch_u8(bus);
        u16::from_le_bytes([lo, hi])
    }

    pub(crate) fn stack_pointer(&self) -> u16 {
        STACK_BASE | (self.sp as u16)
    }

    pub(crate) fn push_u8(&mut self, bus: &mut impl Bus, value: u8) {
        self.write(bus, self.stack_pointer(), value);
        self.sp = self.sp.wrapping_sub(1);
    }

    pub(crate) fn pop_u8(&mut self, bus: &mut impl Bus) -> u8 {
        self.sp = self.sp.wrapping_add(1);
        self.read(bus, self.stack_pointer())
    }

    pub(crate) fn push_u16(&mut self, bus: &mut impl Bus, value: u16) {
        self.push_u8(bus, (value >> 8) as u8);
        self.push_u8(bus, value as u8);
    }

    pub(crate) fn pop_u16(&mut self, bus: &mut impl Bus) -> u16 {
        let lo = self.pop_u8(bus);
        let hi = self.pop_u8(bus);
        u16::from_le_bytes([lo, hi])
    }
}
