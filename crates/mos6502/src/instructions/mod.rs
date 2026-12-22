mod arithmetic;
mod control;
mod flags;
mod load_store;
mod logic;
mod modify;
mod registers;
mod stack;

use crate::addressing::{Access, Mode};
use crate::{Bus, CPU};

impl CPU {
    fn read_operand(&mut self, bus: &mut impl Bus, mode: Mode) -> u8 {
        let operand = self.operand(bus, mode, Access::Read);
        self.load(bus, operand)
    }

    fn implied(&mut self, bus: &mut impl Bus, f: impl FnOnce(&mut Self)) {
        bus.read(self.pc);
        f(self);
    }

    fn set_a(&mut self, value: u8) {
        self.a = value;
        self.set_nz_flag(value);
    }
    fn set_x(&mut self, value: u8) {
        self.x = value;
        self.set_nz_flag(value);
    }
    fn set_y(&mut self, value: u8) {
        self.y = value;
        self.set_nz_flag(value);
    }
}
