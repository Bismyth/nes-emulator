use crate::addressing::Mode;
use crate::{Bus, CPU};

impl CPU {
    pub(crate) fn asl(&mut self, bus: &mut impl Bus, mode: Mode) {
        self.modify(bus, mode, |cpu, v| {
            cpu.status.carry = v & 0x80 != 0;
            v << 1
        });
    }

    pub(crate) fn lsr(&mut self, bus: &mut impl Bus, mode: Mode) {
        self.modify(bus, mode, |cpu, v| {
            cpu.status.carry = v & 0x01 != 0;
            v >> 1
        });
    }

    pub(crate) fn rol(&mut self, bus: &mut impl Bus, mode: Mode) {
        self.modify(bus, mode, |cpu, v| {
            let oc = u8::from(cpu.status.carry);
            cpu.status.carry = v & 0x80 != 0;
            (v << 1) | oc
        });
    }

    pub(crate) fn ror(&mut self, bus: &mut impl Bus, mode: Mode) {
        self.modify(bus, mode, |cpu, v| {
            let oc = u8::from(cpu.status.carry);
            cpu.status.carry = v & 0x01 != 0;
            (v >> 1) | (oc << 7)
        });
    }

    pub(crate) fn inc(&mut self, bus: &mut impl Bus, mode: Mode) {
        self.modify(bus, mode, |_, v| v.wrapping_add(1));
    }

    pub(crate) fn dec(&mut self, bus: &mut impl Bus, mode: Mode) {
        self.modify(bus, mode, |_, v| v.wrapping_sub(1));
    }
}
