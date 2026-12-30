use crate::addressing::{Access, Mode, Operand};
use crate::cpu::IRQ_VECTOR;
use crate::{Bus, Cpu};

impl Cpu {
    fn branch(&mut self, bus: &mut impl Bus, taken: bool) {
        let offset = self.fetch_u8(bus) as i8;
        let first_poll = self.poll_prev;
        if !taken {
            return;
        }

        self.read(bus, self.pc);

        let target = self.pc.wrapping_add(offset as u16);

        let dummy_branch_address = (self.pc & 0xFF00) | (target & 0x00FF);
        if dummy_branch_address != target {
            self.read(bus, dummy_branch_address);
            self.poll_prev |= first_poll;
        } else {
            self.poll_prev = first_poll;
        }
        self.pc = target;
    }

    pub(crate) fn bcs(&mut self, bus: &mut impl Bus) {
        self.branch(bus, self.status.carry);
    }

    pub(crate) fn bcc(&mut self, bus: &mut impl Bus) {
        self.branch(bus, !self.status.carry)
    }

    pub(crate) fn beq(&mut self, bus: &mut impl Bus) {
        self.branch(bus, self.status.zero);
    }

    pub(crate) fn bne(&mut self, bus: &mut impl Bus) {
        self.branch(bus, !self.status.zero);
    }

    pub(crate) fn bmi(&mut self, bus: &mut impl Bus) {
        self.branch(bus, self.status.negative);
    }

    pub(crate) fn bpl(&mut self, bus: &mut impl Bus) {
        self.branch(bus, !self.status.negative);
    }

    pub(crate) fn bvs(&mut self, bus: &mut impl Bus) {
        self.branch(bus, self.status.overflow);
    }

    pub(crate) fn bvc(&mut self, bus: &mut impl Bus) {
        self.branch(bus, !self.status.overflow);
    }

    pub(crate) fn brk(&mut self, bus: &mut impl Bus) {
        self.fetch_u8(bus);
        self.interrupt(bus, IRQ_VECTOR, true);
    }

    pub(crate) fn jmp(&mut self, bus: &mut impl Bus, mode: Mode) {
        let operand = self.operand(bus, mode, Access::Read);
        let addr = match operand {
            Operand::Address(addr) => addr,
            _ => unreachable!("address expected"),
        };

        self.pc = addr;
    }

    pub(crate) fn jsr(&mut self, bus: &mut impl Bus) {
        let lo = self.fetch_u8(bus);
        self.read(bus, self.stack_pointer());
        self.push_u16(bus, self.pc);
        let hi = self.fetch_u8(bus);
        self.pc = u16::from_le_bytes([lo, hi])
    }

    pub(crate) fn rti(&mut self, bus: &mut impl Bus) {
        self.read(bus, self.pc);
        self.read(bus, self.stack_pointer());

        let p = self.pop_u8(bus);
        self.set_status(p);
        self.pc = self.pop_u16(bus);
    }

    pub(crate) fn rts(&mut self, bus: &mut impl Bus) {
        self.read(bus, self.pc);
        self.read(bus, self.stack_pointer());
        self.pc = self.pop_u16(bus);
        self.read(bus, self.pc);
        self.pc = self.pc.wrapping_add(1);
    }

    pub(crate) fn nop(&mut self, bus: &mut impl Bus) {
        self.implied(bus, |_| {});
    }
}
