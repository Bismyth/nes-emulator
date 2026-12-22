use crate::addressing::Mode;
use crate::{Bus, CPU};

impl CPU {
    pub(crate) fn and(&mut self, bus: &mut impl Bus, mode: Mode) {
        let value = self.read_operand(bus, mode);
        self.a &= value;
        self.set_nz_flag(self.a);
    }

    pub(crate) fn bit(&mut self, bus: &mut impl Bus, mode: Mode) {
        let value = self.read_operand(bus, mode);

        self.status.negative = value & 0x80 != 0;
        self.status.overflow = value & 0x40 != 0;
        self.status.zero = self.a & value == 0;
    }

    pub(crate) fn eor(&mut self, bus: &mut impl Bus, mode: Mode) {
        let value = self.read_operand(bus, mode);

        self.a ^= value;
        self.set_nz_flag(self.a);
    }

    pub(crate) fn ora(&mut self, bus: &mut impl Bus, mode: Mode) {
        let value = self.read_operand(bus, mode);

        self.a |= value;
        self.set_nz_flag(self.a);
    }
}
