use crate::{Bus, Cpu};

impl Cpu {
    pub(crate) fn clc(&mut self, bus: &mut impl Bus) {
        self.implied(bus, |c| c.status.carry = false);
    }

    pub(crate) fn sec(&mut self, bus: &mut impl Bus) {
        self.implied(bus, |c| c.status.carry = true);
    }

    pub(crate) fn cld(&mut self, bus: &mut impl Bus) {
        self.implied(bus, |c| c.status.decimal = false);
    }

    pub(crate) fn sed(&mut self, bus: &mut impl Bus) {
        self.implied(bus, |c| c.status.decimal = true);
    }

    pub(crate) fn cli(&mut self, bus: &mut impl Bus) {
        self.implied(bus, |c| c.status.interrupt_disable = false);
    }

    pub(crate) fn sei(&mut self, bus: &mut impl Bus) {
        self.implied(bus, |c| c.status.interrupt_disable = true);
    }

    pub(crate) fn clv(&mut self, bus: &mut impl Bus) {
        self.implied(bus, |c| c.status.overflow = false);
    }
}
