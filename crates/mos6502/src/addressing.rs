use super::{Bus, Cpu};

#[derive(Clone, Copy, Debug)]
pub enum Mode {
    Implied,
    Accumulator,
    Immediate,
    ZeroPage,
    ZeroPageX,
    ZeroPageY,
    // Relative,
    Absolute,
    AbsoluteX,
    AbsoluteY,
    Indirect,
    IndirectX,
    IndirectY,
}

#[derive(Clone, Copy, Debug)]
pub(super) enum Access {
    Read,
    Write,
    ReadModifyWrite,
}

#[derive(Clone, Copy, Debug)]
pub enum Operand {
    // None,
    Accumulator,
    Address(u16),
}

fn at(addr: u16) -> Operand {
    Operand::Address(addr)
}

impl Cpu {
    fn indexed(&mut self, bus: &mut impl Bus, base: u16, index: u8, access: Access) -> Operand {
        let addr = base.wrapping_add(index as u16);
        let unfixed = (base & 0xFF00) | (addr & 0x00FF);
        if unfixed != addr || !matches!(access, Access::Read) {
            self.read(bus, unfixed);
        }
        Operand::Address(addr)
    }

    fn wrapping_read_u16(&mut self, bus: &mut impl Bus, ptr: u16) -> u16 {
        let lo = self.read(bus, ptr);
        let hi = self.read(bus, ptr & 0xFF00 | ptr.wrapping_add(1) & 0x00FF);
        u16::from_le_bytes([lo, hi])
    }

    pub(super) fn unstable_store_address(
        &mut self,
        bus: &mut impl Bus,
        mode: Mode,
    ) -> (u16, u16, bool) {
        let (base, index) = match mode {
            Mode::AbsoluteX | Mode::AbsoluteY => {
                let base = self.fetch_u16(bus);
                let index = if matches!(mode, Mode::AbsoluteX) {
                    self.x
                } else {
                    self.y
                };
                (base, index)
            }
            Mode::IndirectY => {
                let ptr = self.fetch_u8(bus);
                (self.wrapping_read_u16(bus, u16::from(ptr)), self.y)
            }
            _ => unreachable!("invalid addressing mode for unstable store"),
        };
        let addr = base.wrapping_add(u16::from(index));
        let (_, halted) = self.read_with_halt(bus, (base & 0xFF00) | (addr & 0x00FF));
        (base, addr, halted)
    }

    pub(super) fn operand(&mut self, bus: &mut impl Bus, mode: Mode, access: Access) -> Operand {
        match mode {
            Mode::Implied => {
                self.read(bus, self.pc);
                Operand::Accumulator
            }
            Mode::Accumulator => Operand::Accumulator,
            Mode::Immediate => {
                let addr = self.pc;
                self.pc = self.pc.wrapping_add(1);
                Operand::Address(addr)
            }
            Mode::ZeroPage => at(self.fetch_u8(bus) as u16),
            Mode::ZeroPageX => {
                let base = self.fetch_u8(bus);
                self.read(bus, base as u16);
                at(base.wrapping_add(self.x) as u16)
            }
            Mode::ZeroPageY => {
                let base = self.fetch_u8(bus);
                self.read(bus, base as u16);
                at(base.wrapping_add(self.y) as u16)
            }
            Mode::Absolute => at(self.fetch_u16(bus)),
            Mode::AbsoluteX => {
                let base = self.fetch_u16(bus);
                self.indexed(bus, base, self.x, access)
            }
            Mode::AbsoluteY => {
                let base = self.fetch_u16(bus);
                self.indexed(bus, base, self.y, access)
            }
            Mode::Indirect => {
                let ptr = self.fetch_u16(bus);
                at(self.wrapping_read_u16(bus, ptr))
            }
            Mode::IndirectX => {
                let ptr = self.fetch_u8(bus);
                self.read(bus, ptr as u16);
                let value = ptr.wrapping_add(self.x);
                at(self.wrapping_read_u16(bus, value as u16))
            }
            Mode::IndirectY => {
                let ptr = self.fetch_u8(bus);
                let base = self.wrapping_read_u16(bus, ptr as u16);
                self.indexed(bus, base, self.y, access)
            }
        }
    }

    pub(super) fn load(&mut self, bus: &mut impl Bus, operand: Operand) -> u8 {
        match operand {
            Operand::Accumulator => self.a,
            Operand::Address(addr) => self.read(bus, addr),
        }
    }

    pub(super) fn store(&mut self, bus: &mut impl Bus, operand: Operand, value: u8) {
        match operand {
            Operand::Accumulator => self.a = value,
            Operand::Address(addr) => self.write(bus, addr, value),
        }
    }
}
