use crate::addressing::{Access, Mode, Operand};
use crate::{Bus, CPU};

impl CPU {
    fn modify(&mut self, bus: &mut impl Bus, mode: Mode, f: impl FnOnce(&mut Self, u8) -> u8) {
        let operand = self.operand(bus, mode, Access::ReadModifyWrite);
        let value = self.load(bus, operand);
        if let Operand::Accumulator = operand {
            bus.read(self.pc);
        } else {
            self.store(bus, operand, value);
        }
        let result = f(self, value);
        self.set_nz_flag(result);
        self.store(bus, operand, result);
    }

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
