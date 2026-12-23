use crate::{Bus, Cpu};

impl Cpu {
    pub(crate) fn tax(&mut self, bus: &mut impl Bus) {
        self.implied(bus, |c| c.set_x(c.a));
    }

    pub(crate) fn tay(&mut self, bus: &mut impl Bus) {
        self.implied(bus, |c| c.set_y(c.a));
    }

    pub(crate) fn tsx(&mut self, bus: &mut impl Bus) {
        self.implied(bus, |c| c.set_x(c.sp));
    }

    pub(crate) fn txa(&mut self, bus: &mut impl Bus) {
        self.implied(bus, |c| c.set_a(c.x));
    }

    pub(crate) fn txs(&mut self, bus: &mut impl Bus) {
        self.implied(bus, |c| c.sp = c.x);
    }

    pub(crate) fn tya(&mut self, bus: &mut impl Bus) {
        self.implied(bus, |c| c.set_a(c.y));
    }

    pub(crate) fn inx(&mut self, bus: &mut impl Bus) {
        self.implied(bus, |c| c.set_x(c.x.wrapping_add(1)));
    }

    pub(crate) fn iny(&mut self, bus: &mut impl Bus) {
        self.implied(bus, |c| c.set_y(c.y.wrapping_add(1)));
    }

    pub(crate) fn dex(&mut self, bus: &mut impl Bus) {
        self.implied(bus, |c| c.set_x(c.x.wrapping_sub(1)));
    }

    pub(crate) fn dey(&mut self, bus: &mut impl Bus) {
        self.implied(bus, |c| c.set_y(c.y.wrapping_sub(1)));
    }
}
