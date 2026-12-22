use crate::{Bus, CPU};

impl CPU {
    pub(crate) fn tax(&mut self, bus: &mut impl Bus) {
        bus.read(self.pc);
        self.x = self.a;
        self.set_nz_flag(self.a);
    }

    pub(crate) fn tay(&mut self, bus: &mut impl Bus) {
        bus.read(self.pc);
        self.y = self.a;
        self.set_nz_flag(self.a);
    }

    pub(crate) fn tsx(&mut self, bus: &mut impl Bus) {
        bus.read(self.pc);
        self.x = self.sp;
        self.set_nz_flag(self.sp);
    }

    pub(crate) fn txa(&mut self, bus: &mut impl Bus) {
        bus.read(self.pc);
        self.a = self.x;
        self.set_nz_flag(self.x);
    }

    pub(crate) fn txs(&mut self, bus: &mut impl Bus) {
        bus.read(self.pc);
        self.sp = self.x;
    }

    pub(crate) fn tya(&mut self, bus: &mut impl Bus) {
        bus.read(self.pc);
        self.a = self.y;
        self.set_nz_flag(self.y);
    }

    pub(crate) fn inx(&mut self, bus: &mut impl Bus) {
        bus.read(self.pc);

        self.x = self.x.wrapping_add(1);
        self.set_nz_flag(self.x);
    }

    pub(crate) fn iny(&mut self, bus: &mut impl Bus) {
        bus.read(self.pc);

        self.y = self.y.wrapping_add(1);
        self.set_nz_flag(self.y);
    }
    pub(crate) fn dex(&mut self, bus: &mut impl Bus) {
        bus.read(self.pc);

        self.x = self.x.wrapping_sub(1);
        self.set_nz_flag(self.x);
    }

    pub(crate) fn dey(&mut self, bus: &mut impl Bus) {
        bus.read(self.pc);

        self.y = self.y.wrapping_sub(1);
        self.set_nz_flag(self.y);
    }
}
