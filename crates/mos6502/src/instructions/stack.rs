use crate::{Bus, Cpu};

impl Cpu {
    pub(crate) fn pha(&mut self, bus: &mut impl Bus) {
        self.read(bus, self.pc);
        self.push_u8(bus, self.a);
    }

    pub(crate) fn php(&mut self, bus: &mut impl Bus) {
        self.read(bus, self.pc);
        self.push_u8(bus, self.status(true));
    }

    pub(crate) fn pla(&mut self, bus: &mut impl Bus) {
        self.read(bus, self.pc);
        self.read(bus, self.stack_pointer());

        let value = self.pop_u8(bus);
        self.a = value;
        self.set_nz_flag(value);
    }

    pub(crate) fn plp(&mut self, bus: &mut impl Bus) {
        self.read(bus, self.pc);
        self.read(bus, self.stack_pointer());

        let value = self.pop_u8(bus);
        self.set_status(value);
    }
}
