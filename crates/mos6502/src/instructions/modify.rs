use crate::addressing::{Access, Mode, Operand};
use crate::{Bus, CPU};

impl CPU {
    fn read_modify_operand(&mut self, bus: &mut impl Bus, operand: Operand) -> u8 {
        match operand {
            Operand::Accumulator => self.a,
            Operand::Address { addr } => bus.read(addr),
            Operand::AddressWithRead { addr, dummy_addr } => {
                bus.read(dummy_addr);
                bus.read(addr)
            }
            Operand::Immediate(_) => unreachable!("instruction expected"),
        }
    }

    fn write_modify_operand(&mut self, bus: &mut impl Bus, operand: Operand, value: u8) {
        match operand {
            Operand::Accumulator => self.a = value,
            Operand::Address { addr } | Operand::AddressWithRead { addr, .. } => {
                bus.write(addr, value)
            }
            Operand::Immediate(_) => unreachable!("instruction expected"),
        }
    }

    fn modify(&mut self, bus: &mut impl Bus, mode: Mode, f: impl FnOnce(&mut Self, u8) -> u8) {
        let operand = self.operand(bus, mode, Access::ReadModifyWrite);
        let value = self.read_modify_operand(bus, operand);
        if let Operand::Accumulator = operand {
            bus.read(self.pc);
        } else {
            self.write_modify_operand(bus, operand, value);
        }
        let result = f(self, value);
        self.set_nz_flag(result);
        self.write_modify_operand(bus, operand, result);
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
        let operand = self.operand(bus, mode, Access::ReadModifyWrite);
        let mut value = self.read_modify_operand(bus, operand);

        self.write_modify_operand(bus, operand, value);
        value = value.wrapping_add(1);
        self.write_modify_operand(bus, operand, value);
        self.set_nz_flag(value);
    }

    pub(crate) fn dec(&mut self, bus: &mut impl Bus, mode: Mode) {
        let operand = self.operand(bus, mode, Access::ReadModifyWrite);
        let mut value = self.read_modify_operand(bus, operand);

        self.write_modify_operand(bus, operand, value);
        value = value.wrapping_sub(1);
        self.write_modify_operand(bus, operand, value);
        self.set_nz_flag(value);
    }
}
