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
}
