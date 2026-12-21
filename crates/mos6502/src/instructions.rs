use super::{Bus, CPU, Mode, Operand};

fn to_addr(operand: Operand) -> u16 {
    match operand {
        Operand::Address { addr, .. } => addr,
        _ => unreachable!("instruction expected"),
    }
}

impl CPU {
    pub(super) fn adc(&mut self, bus: &mut impl Bus, mode: Mode) {
        let operand = self.operand(bus, mode);
        let value = self.load(bus, operand);

        let sum = self.a as u16 + value as u16 + self.carry as u16;
        let result = sum as u8;

        self.carry = sum > 0xFF;
        self.overflow = (!(self.a ^ value) & (self.a ^ result) & 0x80) != 0;
        self.set_nz_flag(result);
        self.a = result;
    }

    pub(super) fn and(&mut self, bus: &mut impl Bus, mode: Mode) {
        let operand = self.operand(bus, mode);
        let value = self.load(bus, operand);

        let result = self.a & value;

        self.set_nz_flag(result);
        self.a = result;
    }

    pub(super) fn asl(&mut self, bus: &mut impl Bus, mode: Mode) {
        let operand = self.operand(bus, mode);
        let value = self.load(bus, operand);

        if let Operand::Address { .. } = operand {
            self.store(bus, operand, value);
        }

        let result = value << 1;
        self.carry = value & 0x80 != 0;
        self.set_nz_flag(result);
        self.store(bus, operand, result);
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

        self.negative = value & 0x40 != 0;
    }

    pub(super) fn bmi(&mut self, bus: &mut impl Bus, mode: Mode) {
        todo!()
    }

    pub(super) fn bne(&mut self, bus: &mut impl Bus, mode: Mode) {
        todo!()
    }

    pub(super) fn bpl(&mut self, bus: &mut impl Bus, mode: Mode) {
        todo!()
    }

    pub(super) fn brk(&mut self, bus: &mut impl Bus, mode: Mode) {
        todo!()
    }

    pub(super) fn bvc(&mut self, bus: &mut impl Bus, mode: Mode) {
        todo!()
    }

    pub(super) fn bvs(&mut self, bus: &mut impl Bus, mode: Mode) {
        todo!()
    }

    pub(super) fn clc(&mut self, bus: &mut impl Bus, mode: Mode) {
        todo!()
    }

    pub(super) fn cld(&mut self, bus: &mut impl Bus, mode: Mode) {
        todo!()
    }

    pub(super) fn cli(&mut self, bus: &mut impl Bus, mode: Mode) {
        todo!()
    }

    pub(super) fn clv(&mut self, bus: &mut impl Bus, mode: Mode) {
        todo!()
    }

    pub(super) fn cmp(&mut self, bus: &mut impl Bus, mode: Mode) {
        todo!()
    }

    pub(super) fn cpx(&mut self, bus: &mut impl Bus, mode: Mode) {
        todo!()
    }

    pub(super) fn cpy(&mut self, bus: &mut impl Bus, mode: Mode) {
        todo!()
    }

    pub(super) fn dec(&mut self, bus: &mut impl Bus, mode: Mode) {
        todo!()
    }

    pub(super) fn dex(&mut self, bus: &mut impl Bus, mode: Mode) {
        todo!()
    }

    pub(super) fn dey(&mut self, bus: &mut impl Bus, mode: Mode) {
        todo!()
    }

    pub(super) fn eor(&mut self, bus: &mut impl Bus, mode: Mode) {
        todo!()
    }

    pub(super) fn inc(&mut self, bus: &mut impl Bus, mode: Mode) {
        todo!()
    }

    pub(super) fn inx(&mut self, bus: &mut impl Bus, mode: Mode) {
        todo!()
    }

    pub(super) fn iny(&mut self, bus: &mut impl Bus, mode: Mode) {
        todo!()
    }

    pub(super) fn jmp(&mut self, bus: &mut impl Bus, mode: Mode) {
        self.pc = to_addr(self.operand(bus, mode));
    }

    pub(super) fn jsr(&mut self, bus: &mut impl Bus, mode: Mode) {
        todo!()
    }

    pub(super) fn lda(&mut self, bus: &mut impl Bus, mode: Mode) {
        todo!()
    }

    pub(super) fn ldx(&mut self, bus: &mut impl Bus, mode: Mode) {
        todo!()
    }

    pub(super) fn ldy(&mut self, bus: &mut impl Bus, mode: Mode) {
        todo!()
    }

    pub(super) fn lsr(&mut self, bus: &mut impl Bus, mode: Mode) {
        todo!()
    }

    pub(super) fn nop(&mut self, bus: &mut impl Bus, mode: Mode) {
        todo!()
    }

    pub(super) fn ora(&mut self, bus: &mut impl Bus, mode: Mode) {
        todo!()
    }

    pub(super) fn pha(&mut self, bus: &mut impl Bus, mode: Mode) {
        todo!()
    }

    pub(super) fn php(&mut self, bus: &mut impl Bus, mode: Mode) {
        todo!()
    }

    pub(super) fn pla(&mut self, bus: &mut impl Bus, mode: Mode) {
        todo!()
    }

    pub(super) fn plp(&mut self, bus: &mut impl Bus, mode: Mode) {
        todo!()
    }

    pub(super) fn rol(&mut self, bus: &mut impl Bus, mode: Mode) {
        todo!()
    }

    pub(super) fn ror(&mut self, bus: &mut impl Bus, mode: Mode) {
        todo!()
    }

    pub(super) fn rti(&mut self, bus: &mut impl Bus, mode: Mode) {
        todo!()
    }

    pub(super) fn rts(&mut self, bus: &mut impl Bus, mode: Mode) {
        todo!()
    }

    pub(super) fn sbc(&mut self, bus: &mut impl Bus, mode: Mode) {
        todo!()
    }

    pub(super) fn sec(&mut self, bus: &mut impl Bus, mode: Mode) {
        todo!()
    }

    pub(super) fn sed(&mut self, bus: &mut impl Bus, mode: Mode) {
        todo!()
    }

    pub(super) fn sei(&mut self, bus: &mut impl Bus, mode: Mode) {
        todo!()
    }

    pub(super) fn sta(&mut self, bus: &mut impl Bus, mode: Mode) {
        todo!()
    }

    pub(super) fn stx(&mut self, bus: &mut impl Bus, mode: Mode) {
        todo!()
    }

    pub(super) fn sty(&mut self, bus: &mut impl Bus, mode: Mode) {
        todo!()
    }

    pub(super) fn tax(&mut self, bus: &mut impl Bus, mode: Mode) {
        todo!()
    }

    pub(super) fn tay(&mut self, bus: &mut impl Bus, mode: Mode) {
        todo!()
    }

    pub(super) fn tsx(&mut self, bus: &mut impl Bus, mode: Mode) {
        todo!()
    }

    pub(super) fn txa(&mut self, bus: &mut impl Bus, mode: Mode) {
        todo!()
    }

    pub(super) fn txs(&mut self, bus: &mut impl Bus, mode: Mode) {
        todo!()
    }

    pub(super) fn tya(&mut self, bus: &mut impl Bus, mode: Mode) {
        todo!()
    }
}
