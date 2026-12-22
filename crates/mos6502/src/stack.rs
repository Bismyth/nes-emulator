use super::{Bus, CPU};

impl CPU {
    pub(crate) fn stack_pointer(&self) -> u16 {
        0x0100 | (self.sp as u16)
    }

    pub(crate) fn push_u8(&mut self, bus: &mut impl Bus, value: u8) {
        bus.write(self.stack_pointer(), value);
        self.sp = self.sp.wrapping_sub(1);
    }

    pub(crate) fn pop_u8(&mut self, bus: &mut impl Bus) -> u8 {
        self.sp = self.sp.wrapping_add(1);
        bus.read(self.stack_pointer())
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
