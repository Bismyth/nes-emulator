use crate::{
    Bus, Cpu,
    addressing::{Access, Mode, Operand},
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

    pub(crate) fn sha(&mut self, bus: &mut impl Bus, mode: Mode) {
        self.unstable_store(bus, mode, self.a & self.x);
    }

    pub(crate) fn tas(&mut self, bus: &mut impl Bus, mode: Mode) {
        self.unstable_store(bus, mode, self.a & self.x);
        self.sp = self.a & self.x;
    }

    pub(crate) fn shy(&mut self, bus: &mut impl Bus, mode: Mode) {
        self.unstable_store(bus, mode, self.y);
    }

    pub(crate) fn shx(&mut self, bus: &mut impl Bus, mode: Mode) {
        self.unstable_store(bus, mode, self.x);
    }

    fn unstable_store(&mut self, bus: &mut impl Bus, mode: Mode, register: u8) {
        let (base, addr, halted) = self.unstable_store_address(bus, mode);
        let value = if halted {
            register
        } else {
            register & ((base >> 8) as u8).wrapping_add(1)
        };
        let target = if (base & 0xFF00) != (addr & 0xFF00) {
            u16::from_le_bytes([addr as u8, ((addr >> 8) as u8) & register])
        } else {
            addr
        };
        self.store(bus, Operand::Address(target), value);
    }

    pub(crate) fn las(&mut self, bus: &mut impl Bus, mode: Mode) {
        let value = self.read_operand(bus, mode);
        let result = value & self.sp;
        self.sp = result;
        self.a = result;
        self.x = result;
        self.set_nz_flag(result);
    }

    pub(crate) fn anc(&mut self, bus: &mut impl Bus, mode: Mode) {
        let value = self.read_operand(bus, mode);
        self.a &= value;
        self.set_nz_flag(self.a);
        self.status.carry = self.a & 0x80 != 0;
    }

    pub(crate) fn alr(&mut self, bus: &mut impl Bus, mode: Mode) {
        let value = self.read_operand(bus, mode);

        let result = self.a & value;
        self.status.carry = result & 0x01 != 0;
        self.set_a(result >> 1);
    }

    pub(crate) fn arr(&mut self, bus: &mut impl Bus, mode: Mode) {
        let value = self.read_operand(bus, mode);

        let register = self.a & value;
        let oc = u8::from(self.status.carry);
        let result = (register >> 1) | (oc << 7);

        self.status.carry = result & 0x40 != 0;
        self.status.overflow = ((result >> 6) ^ (result >> 5)) & 1 != 0;
        self.set_a(result);
    }

    pub(crate) fn sbx(&mut self, bus: &mut impl Bus, mode: Mode) {
        let value = self.read_operand(bus, mode);

        let register = self.a & self.x;

        let result = register.wrapping_sub(value);
        self.status.carry = register >= value;
        self.set_nz_flag(result);
        self.set_x(result);
    }

    //highly unstable
    pub(crate) fn ane(&mut self, bus: &mut impl Bus, mode: Mode) {
        let value = self.read_operand(bus, mode);
        self.set_a((self.a | 0xEE) & self.x & value);
    }

    pub(crate) fn lxa(&mut self, bus: &mut impl Bus, mode: Mode) {
        let value = self.read_operand(bus, mode);

        let result = (self.a | 0xEE) & value;

        self.x = result;
        self.set_a(result);
    }
}
