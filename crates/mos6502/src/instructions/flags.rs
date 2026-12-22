use crate::{Bus, CPU};

impl CPU {
    pub(crate) fn clc(&mut self, bus: &mut impl Bus) {
        bus.read(self.pc);
        self.status.carry = false;
    }

    pub(crate) fn cld(&mut self, bus: &mut impl Bus) {
        bus.read(self.pc);
        self.status.decimal = false;
    }

    pub(crate) fn cli(&mut self, bus: &mut impl Bus) {
        bus.read(self.pc);
        self.status.interupt_disable = false;
    }

    pub(crate) fn clv(&mut self, bus: &mut impl Bus) {
        bus.read(self.pc);
        self.status.overflow = false;
    }

    pub(crate) fn sec(&mut self, bus: &mut impl Bus) {
        bus.read(self.pc);
        self.status.carry = true;
    }

    pub(crate) fn sed(&mut self, bus: &mut impl Bus) {
        bus.read(self.pc);
        self.status.decimal = true;
    }

    pub(crate) fn sei(&mut self, bus: &mut impl Bus) {
        bus.read(self.pc);
        self.status.interupt_disable = true;
    }
}
