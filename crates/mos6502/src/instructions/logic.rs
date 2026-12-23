use crate::addressing::Mode;
use crate::{Bus, Cpu};

impl Cpu {
    pub(crate) fn and(&mut self, bus: &mut impl Bus, mode: Mode) {
        let value = self.read_operand(bus, mode);
        self.set_a(self.a & value);
    }

    pub(crate) fn bit(&mut self, bus: &mut impl Bus, mode: Mode) {
        let value = self.read_operand(bus, mode);

        self.status.negative = value & 0x80 != 0;
        self.status.overflow = value & 0x40 != 0;
        self.status.zero = self.a & value == 0;
    }

    pub(crate) fn eor(&mut self, bus: &mut impl Bus, mode: Mode) {
        let value = self.read_operand(bus, mode);
        self.set_a(self.a ^ value);
    }

    pub(crate) fn ora(&mut self, bus: &mut impl Bus, mode: Mode) {
        let value = self.read_operand(bus, mode);
        self.set_a(self.a | value);
    }
}
