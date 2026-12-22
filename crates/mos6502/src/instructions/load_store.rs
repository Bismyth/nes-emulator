use crate::addressing::{Access, Mode};
use crate::{Bus, CPU};

impl CPU {
    pub(crate) fn lda(&mut self, bus: &mut impl Bus, mode: Mode) {
        let value = self.read_operand(bus, mode);

        self.set_nz_flag(value);
        self.a = value;
    }

    pub(crate) fn ldx(&mut self, bus: &mut impl Bus, mode: Mode) {
        let value = self.read_operand(bus, mode);

        self.set_nz_flag(value);
        self.x = value;
    }

    pub(crate) fn ldy(&mut self, bus: &mut impl Bus, mode: Mode) {
        let value = self.read_operand(bus, mode);

        self.set_nz_flag(value);
        self.y = value;
    }

    pub(crate) fn sta(&mut self, bus: &mut impl Bus, mode: Mode) {
        let operand = self.operand(bus, mode, Access::Write);
        self.store(bus, operand, self.a)
    }

    pub(crate) fn stx(&mut self, bus: &mut impl Bus, mode: Mode) {
        let operand = self.operand(bus, mode, Access::Write);
        self.store(bus, operand, self.x);
    }

    pub(crate) fn sty(&mut self, bus: &mut impl Bus, mode: Mode) {
        let operand = self.operand(bus, mode, Access::Write);
        self.store(bus, operand, self.y);
    }
}
