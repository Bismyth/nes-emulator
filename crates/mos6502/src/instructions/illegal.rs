use crate::{
    Bus, Cpu,
    addressing::{Access, Mode},
};

impl Cpu {
    pub(crate) fn read_nop(&mut self, bus: &mut impl Bus, mode: Mode) {
        self.read_operand(bus, mode);
    }

    pub(crate) fn lax(&mut self, bus: &mut impl Bus, mode: Mode) {
        let value = self.read_operand(bus, mode);
        self.set_a(value);
        self.set_x(value);
    }

    pub(crate) fn sax(&mut self, bus: &mut impl Bus, mode: Mode) {
        let operand = self.operand(bus, mode, Access::Write);

        let value = self.a & self.x;
        self.store(bus, operand, value);
    }

    pub(crate) fn dcp(&mut self, bus: &mut impl Bus, mode: Mode) {
        let value = self.modify(bus, mode, |_, v| v.wrapping_sub(1));
        self.compare(self.a, value);
    }

    pub(crate) fn isc(&mut self, bus: &mut impl Bus, mode: Mode) {
        let value = self.modify(bus, mode, |_, v| v.wrapping_add(1));
        self.add_with_carry(!value);
    }

    pub(crate) fn slo(&mut self, bus: &mut impl Bus, mode: Mode) {
        let value = self.modify(bus, mode, |cpu, v| {
            cpu.status.carry = v & 0x80 != 0;
            v << 1
        });
        self.set_a(self.a | value);
    }

    pub(crate) fn rla(&mut self, bus: &mut impl Bus, mode: Mode) {
        let value = self.modify(bus, mode, |cpu, v| {
            let oc = u8::from(cpu.status.carry);
            cpu.status.carry = v & 0x80 != 0;
            (v << 1) | oc
        });
        self.set_a(self.a & value);
    }

    pub(crate) fn sre(&mut self, bus: &mut impl Bus, mode: Mode) {
        let value = self.modify(bus, mode, |cpu, v| {
            cpu.status.carry = v & 0x01 != 0;
            v >> 1
        });
        self.set_a(self.a ^ value);
    }

    pub(crate) fn rra(&mut self, bus: &mut impl Bus, mode: Mode) {
        let value = self.modify(bus, mode, |cpu, v| {
            let oc = u8::from(cpu.status.carry);
            cpu.status.carry = v & 0x01 != 0;
            (v >> 1) | (oc << 7)
        });
        self.add_with_carry(value);
    }
}
