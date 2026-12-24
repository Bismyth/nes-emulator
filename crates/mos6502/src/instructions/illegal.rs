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
        let operand = self.operand(bus, mode, Access::Write);

        if let Operand::Address(addr) = operand {
            let base = addr.wrapping_sub(self.y as u16);
            let value = self.a & self.x & ((base >> 8) as u8).wrapping_add(1);

            let page_crossed = (base & 0xFF00) != (addr & 0xFF00);
            let target = if page_crossed {
                u16::from_le_bytes([addr as u8, value])
            } else {
                addr
            };
            self.store(bus, Operand::Address(target), value);
        }
    }

    pub(crate) fn tas(&mut self, bus: &mut impl Bus, mode: Mode) {
        let operand = self.operand(bus, mode, Access::Write);

        if let Operand::Address(addr) = operand {
            let base = addr.wrapping_sub(self.y as u16);
            let value = self.a & self.x & ((base >> 8) as u8).wrapping_add(1);

            let page_crossed = (base & 0xFF00) != (addr & 0xFF00);
            let target = if page_crossed {
                u16::from_le_bytes([addr as u8, value])
            } else {
                addr
            };
            self.sp = self.a & self.x;
            self.store(bus, Operand::Address(target), value);
        }
    }

    pub(crate) fn shy(&mut self, bus: &mut impl Bus, mode: Mode) {
        let operand = self.operand(bus, mode, Access::Write);

        if let Operand::Address(addr) = operand {
            let base = addr.wrapping_sub(self.x as u16);
            let value = self.y & ((base >> 8) as u8).wrapping_add(1);

            let page_crossed = (base & 0xFF00) != (addr & 0xFF00);
            let target = if page_crossed {
                u16::from_le_bytes([addr as u8, value])
            } else {
                addr
            };
            self.store(bus, Operand::Address(target), value);
        }
    }

    pub(crate) fn shx(&mut self, bus: &mut impl Bus, mode: Mode) {
        let operand = self.operand(bus, mode, Access::Write);

        if let Operand::Address(addr) = operand {
            let base = addr.wrapping_sub(self.y as u16);
            let value = self.x & ((base >> 8) as u8).wrapping_add(1);

            let page_crossed = (base & 0xFF00) != (addr & 0xFF00);
            let target = if page_crossed {
                u16::from_le_bytes([addr as u8, value])
            } else {
                addr
            };
            self.store(bus, Operand::Address(target), value);
        }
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

    // pub(crate) fn alr
}
