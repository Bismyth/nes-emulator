use crate::addressing::Mode;
use crate::{Bus, CPU};

impl CPU {
    pub(crate) fn add_with_carry(&mut self, value: u8) {
        let sum = self.a as u16 + value as u16 + self.status.carry as u16;
        let result = sum as u8;

        self.status.carry = sum > 0xFF;
        self.status.overflow = (!(self.a ^ value) & (self.a ^ result) & 0x80) != 0;
        self.set_nz_flag(result);
        self.a = result;
    }

    pub(crate) fn adc(&mut self, bus: &mut impl Bus, mode: Mode) {
        let value = self.read_operand(bus, mode);
        self.add_with_carry(value);
    }

    pub(crate) fn compare(&mut self, register: u8, value: u8) {
        let result = register.wrapping_sub(value);
        self.status.carry = register >= value;
        self.set_nz_flag(result);
    }

    pub(crate) fn cmp(&mut self, bus: &mut impl Bus, mode: Mode) {
        let value = self.read_operand(bus, mode);
        self.compare(self.a, value);
    }

    pub(crate) fn cpx(&mut self, bus: &mut impl Bus, mode: Mode) {
        let value = self.read_operand(bus, mode);
        self.compare(self.x, value);
    }

    pub(crate) fn cpy(&mut self, bus: &mut impl Bus, mode: Mode) {
        let value = self.read_operand(bus, mode);
        self.compare(self.y, value);
    }

    pub(crate) fn sbc(&mut self, bus: &mut impl Bus, mode: Mode) {
        let value = self.read_operand(bus, mode);
        self.add_with_carry(!value);
    }
}
