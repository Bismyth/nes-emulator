mod arithmetic;
mod control;
mod flags;
mod illegal;
mod load_store;
mod logic;
mod modify;
mod registers;
mod stack;

use crate::addressing::{Access, Mode, Operand};
use crate::{Bus, Cpu};

impl Cpu {
    fn read_operand(&mut self, bus: &mut impl Bus, mode: Mode) -> u8 {
        let operand = self.operand(bus, mode, Access::Read);
        self.load(bus, operand)
    }

    fn implied(&mut self, bus: &mut impl Bus, f: impl FnOnce(&mut Self)) {
        self.read(bus, self.pc);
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

    fn modify(
        &mut self,
        bus: &mut impl Bus,
        mode: Mode,
        f: impl FnOnce(&mut Self, u8) -> u8,
    ) -> u8 {
        let operand = self.operand(bus, mode, Access::ReadModifyWrite);
        let value = self.load(bus, operand);
        if let Operand::Accumulator = operand {
            self.read(bus, self.pc);
        } else {
            self.store(bus, operand, value);
        }
        let result = f(self, value);
        self.set_nz_flag(result);
        self.store(bus, operand, result);
        result
    }
}
