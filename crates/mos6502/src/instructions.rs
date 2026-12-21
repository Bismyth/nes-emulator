use super::{Bus, CPU, Mode, Operand};

fn to_addr(operand: Operand) -> u16 {
    match operand {
        Operand::Address { addr, .. } => addr,
        _ => unreachable!("instruction expected"),
    }
}

impl CPU {
    fn read_modify_operand(&mut self, bus: &mut impl Bus, operand: Operand) -> u8 {
        match operand {
            Operand::Accumulator => self.a,
            Operand::Address {
                addr, dummy_addr, ..
            } => {
                if let Some(dummy_addr) = dummy_addr {
                    bus.read(dummy_addr);
                }
                bus.read(addr)
            }
            Operand::None | Operand::Immediate(_) => unreachable!("instruction expected"),
        }
    }

    fn write_modify_operand(&mut self, bus: &mut impl Bus, operand: Operand, value: u8) {
        match operand {
            Operand::Accumulator => self.a = value,
            Operand::Address { addr, .. } => bus.write(addr, value),
            Operand::None | Operand::Immediate(_) => unreachable!("instruction expected"),
        }
    }

    fn read_operand(&mut self, bus: &mut impl Bus, mode: Mode) -> u8 {
        let operand = self.operand(bus, mode);
        self.load(bus, operand)
    }

    fn add_with_carry(&mut self, value: u8) {
        let sum = self.a as u16 + value as u16 + self.carry as u16;
        let result = sum as u8;

        self.carry = sum > 0xFF;
        self.overflow = (!(self.a ^ value) & (self.a ^ result) & 0x80) != 0;
        self.set_nz_flag(result);
        self.a = result;
    }

    pub(super) fn adc(&mut self, bus: &mut impl Bus, mode: Mode) {
        let value = self.read_operand(bus, mode);
        self.add_with_carry(value);
    }

    pub(super) fn and(&mut self, bus: &mut impl Bus, mode: Mode) {
        let value = self.read_operand(bus, mode);
        self.a &= value;
        self.set_nz_flag(self.a);
    }

    pub(super) fn asl(&mut self, bus: &mut impl Bus, mode: Mode) {
        let operand = self.operand(bus, mode);
        let value = self.read_modify_operand(bus, operand);

        if let Operand::Address { .. } = operand {
            self.write_modify_operand(bus, operand, value);
        } else {
            bus.read(self.pc);
        }

        let result = value << 1;
        self.carry = value & 0x80 != 0;
        self.set_nz_flag(result);
        self.write_modify_operand(bus, operand, result);
    }

    pub(super) fn bcc(&mut self, bus: &mut impl Bus) {
        self.branch(bus, !self.carry)
    }

    pub(super) fn bcs(&mut self, bus: &mut impl Bus) {
        self.branch(bus, self.carry);
    }

    pub(super) fn beq(&mut self, bus: &mut impl Bus) {
        self.branch(bus, self.zero);
    }

    pub(super) fn bit(&mut self, bus: &mut impl Bus, mode: Mode) {
        let operand = self.operand(bus, mode);
        let value = self.load(bus, operand);

        self.negative = value & 0x80 != 0;
        self.overflow = value & 0x40 != 0;
        self.zero = self.a & value == 0;
    }

    pub(super) fn bmi(&mut self, bus: &mut impl Bus) {
        self.branch(bus, self.negative);
    }

    pub(super) fn bne(&mut self, bus: &mut impl Bus) {
        self.branch(bus, !self.zero);
    }

    pub(super) fn bpl(&mut self, bus: &mut impl Bus) {
        self.branch(bus, !self.negative);
    }

    pub(super) fn brk(&mut self, bus: &mut impl Bus) {
        bus.read(self.pc);

        self.push_u16(bus, self.pc);
        self.push_u8(bus, self.status(true));

        let lo = bus.read(0xFFFE);
        let hi = bus.read(0xFFFF);

        self.pc = u16::from_le_bytes([lo, hi]);
    }

    pub(super) fn bvc(&mut self, bus: &mut impl Bus) {
        self.branch(bus, !self.overflow);
    }

    pub(super) fn bvs(&mut self, bus: &mut impl Bus) {
        self.branch(bus, self.overflow);
    }

    pub(super) fn clc(&mut self, bus: &mut impl Bus) {
        bus.read(self.pc);
        self.carry = false;
    }

    pub(super) fn cld(&mut self, bus: &mut impl Bus) {
        bus.read(self.pc);
        self.decimal = false;
    }

    pub(super) fn cli(&mut self, bus: &mut impl Bus) {
        bus.read(self.pc);
        self.interupt_disable = false;
    }

    pub(super) fn clv(&mut self, bus: &mut impl Bus) {
        bus.read(self.pc);
        self.overflow = false;
    }

    fn compare(&mut self, register: u8, value: u8) {
        let result = register.wrapping_sub(value);
        self.carry = register >= value;
        self.set_nz_flag(result);
    }

    pub(super) fn cmp(&mut self, bus: &mut impl Bus, mode: Mode) {
        let value = self.read_operand(bus, mode);
        self.compare(self.a, value);
    }

    pub(super) fn cpx(&mut self, bus: &mut impl Bus, mode: Mode) {
        let value = self.read_operand(bus, mode);
        self.compare(self.x, value);
    }

    pub(super) fn cpy(&mut self, bus: &mut impl Bus, mode: Mode) {
        let value = self.read_operand(bus, mode);
        self.compare(self.y, value);
    }

    pub(super) fn dec(&mut self, bus: &mut impl Bus, mode: Mode) {
        let operand = self.operand(bus, mode);
        let mut value = self.read_modify_operand(bus, operand);

        self.write_modify_operand(bus, operand, value);
        value = value.wrapping_sub(1);
        self.write_modify_operand(bus, operand, value);
        self.set_nz_flag(value);
    }

    pub(super) fn dex(&mut self, bus: &mut impl Bus) {
        bus.read(self.pc);

        self.x = self.x.wrapping_sub(1);
        self.set_nz_flag(self.x);
    }

    pub(super) fn dey(&mut self, bus: &mut impl Bus) {
        bus.read(self.pc);

        self.y = self.y.wrapping_sub(1);
        self.set_nz_flag(self.y);
    }

    pub(super) fn eor(&mut self, bus: &mut impl Bus, mode: Mode) {
        let value = self.read_operand(bus, mode);

        self.a ^= value;
        self.set_nz_flag(self.a);
    }

    pub(super) fn inc(&mut self, bus: &mut impl Bus, mode: Mode) {
        let operand = self.operand(bus, mode);
        let mut value = self.read_modify_operand(bus, operand);

        self.write_modify_operand(bus, operand, value);
        value = value.wrapping_add(1);
        self.write_modify_operand(bus, operand, value);
        self.set_nz_flag(value);
    }

    pub(super) fn inx(&mut self, bus: &mut impl Bus) {
        bus.read(self.pc);

        self.x = self.x.wrapping_add(1);
        self.set_nz_flag(self.x);
    }

    pub(super) fn iny(&mut self, bus: &mut impl Bus) {
        bus.read(self.pc);

        self.y = self.y.wrapping_add(1);
        self.set_nz_flag(self.y);
    }

    pub(super) fn jmp(&mut self, bus: &mut impl Bus, mode: Mode) {
        self.pc = to_addr(self.operand(bus, mode));
    }

    pub(super) fn jsr(&mut self, bus: &mut impl Bus) {
        let lo = self.fetch_u8(bus);
        bus.read(self.stack_pointer());
        self.push_u16(bus, self.pc);
        let hi = self.fetch_u8(bus);
        self.pc = u16::from_le_bytes([lo, hi])
    }

    pub(super) fn lda(&mut self, bus: &mut impl Bus, mode: Mode) {
        let value = self.read_operand(bus, mode);

        self.a = value;
        self.set_nz_flag(value);
    }

    pub(super) fn ldx(&mut self, bus: &mut impl Bus, mode: Mode) {
        let value = self.read_operand(bus, mode);

        self.set_nz_flag(value);
        self.x = value;
    }

    pub(super) fn ldy(&mut self, bus: &mut impl Bus, mode: Mode) {
        let value = self.read_operand(bus, mode);

        self.set_nz_flag(value);
        self.y = value;
    }

    pub(super) fn lsr(&mut self, bus: &mut impl Bus, mode: Mode) {
        let operand = self.operand(bus, mode);
        let value = self.read_modify_operand(bus, operand);

        if let Operand::Address { .. } = operand {
            self.write_modify_operand(bus, operand, value);
        } else {
            bus.read(self.pc);
        }

        let result = value >> 1;
        self.carry = value & 0x01 != 0;
        self.set_nz_flag(result);
        self.write_modify_operand(bus, operand, result);
    }

    pub(super) fn nop(&mut self, bus: &mut impl Bus) {
        bus.read(self.pc);
    }

    pub(super) fn ora(&mut self, bus: &mut impl Bus, mode: Mode) {
        let value = self.read_operand(bus, mode);

        self.a |= value;
        self.set_nz_flag(self.a);
    }

    pub(super) fn pha(&mut self, bus: &mut impl Bus) {
        bus.read(self.pc);
        self.push_u8(bus, self.a);
    }

    pub(super) fn php(&mut self, bus: &mut impl Bus) {
        bus.read(self.pc);
        self.push_u8(bus, self.status(true));
    }

    pub(super) fn pla(&mut self, bus: &mut impl Bus) {
        bus.read(self.pc);
        bus.read(self.stack_pointer());

        let value = self.pop_u8(bus);
        self.a = value;
        self.set_nz_flag(value);
    }

    pub(super) fn plp(&mut self, bus: &mut impl Bus) {
        bus.read(self.pc);
        bus.read(self.stack_pointer());

        let value = self.pop_u8(bus);
        self.set_status(value);
    }

    pub(super) fn rol(&mut self, bus: &mut impl Bus, mode: Mode) {
        let operand = self.operand(bus, mode);
        let value = self.read_modify_operand(bus, operand);

        if let Operand::Address { .. } = operand {
            self.write_modify_operand(bus, operand, value);
        } else {
            bus.read(self.pc);
        }

        let result = (value << 1) | u8::from(self.carry);
        self.carry = value & 0x80 != 0;
        self.set_nz_flag(result);
        self.write_modify_operand(bus, operand, result);
    }

    pub(super) fn ror(&mut self, bus: &mut impl Bus, mode: Mode) {
        let operand = self.operand(bus, mode);
        let value = self.read_modify_operand(bus, operand);

        if let Operand::Address { .. } = operand {
            self.write_modify_operand(bus, operand, value);
        } else {
            bus.read(self.pc);
        }

        let result = (value >> 1) | (u8::from(self.carry) << 7);
        self.carry = value & 0x01 != 0;
        self.set_nz_flag(result);
        self.write_modify_operand(bus, operand, result);
    }

    pub(super) fn rti(&mut self, bus: &mut impl Bus) {
        bus.read(self.pc);
        bus.read(self.stack_pointer());

        let p = self.pop_u8(bus);
        self.set_status(p);
        let lo = self.pop_u8(bus);
        let hi = self.pop_u8(bus);
        self.pc = u16::from_le_bytes([lo, hi]);
    }

    pub(super) fn rts(&mut self, bus: &mut impl Bus) {
        bus.read(self.pc);
        bus.read(self.stack_pointer());
        self.pc = self.pop_u16(bus);
        bus.read(self.pc);
        self.pc = self.pc.wrapping_add(1);
    }

    pub(super) fn sbc(&mut self, bus: &mut impl Bus, mode: Mode) {
        let value = self.read_operand(bus, mode);
        self.add_with_carry(!value);
    }

    pub(super) fn sec(&mut self, bus: &mut impl Bus) {
        bus.read(self.pc);
        self.carry = true;
    }

    pub(super) fn sed(&mut self, bus: &mut impl Bus) {
        bus.read(self.pc);
        self.decimal = true;
    }

    pub(super) fn sei(&mut self, bus: &mut impl Bus) {
        bus.read(self.pc);
        self.interupt_disable = true;
    }

    pub(super) fn sta(&mut self, bus: &mut impl Bus, mode: Mode) {
        let operand = self.operand(bus, mode);
        self.store(bus, operand, self.a)
    }

    pub(super) fn stx(&mut self, bus: &mut impl Bus, mode: Mode) {
        let operand = self.operand(bus, mode);
        self.store(bus, operand, self.x);
    }

    pub(super) fn sty(&mut self, bus: &mut impl Bus, mode: Mode) {
        let operand = self.operand(bus, mode);
        self.store(bus, operand, self.y);
    }

    pub(super) fn tax(&mut self, bus: &mut impl Bus) {
        bus.read(self.pc);
        self.x = self.a;
        self.set_nz_flag(self.a);
    }

    pub(super) fn tay(&mut self, bus: &mut impl Bus) {
        bus.read(self.pc);
        self.y = self.a;
        self.set_nz_flag(self.a);
    }

    pub(super) fn tsx(&mut self, bus: &mut impl Bus) {
        bus.read(self.pc);
        self.x = self.sp;
        self.set_nz_flag(self.sp);
    }

    pub(super) fn txa(&mut self, bus: &mut impl Bus) {
        bus.read(self.pc);
        self.a = self.x;
        self.set_nz_flag(self.x);
    }

    pub(super) fn txs(&mut self, bus: &mut impl Bus) {
        bus.read(self.pc);
        self.sp = self.x;
    }

    pub(super) fn tya(&mut self, bus: &mut impl Bus) {
        bus.read(self.pc);
        self.a = self.y;
        self.set_nz_flag(self.y);
    }
}
