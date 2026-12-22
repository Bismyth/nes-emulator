use super::{Bus, CPU};

#[derive(Clone, Copy, Debug)]
pub enum Mode {
    // Implied,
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
    Immediate(u8),
    Address { addr: u16 },
    AddressWithRead { addr: u16, dummy_addr: u16 },
}

fn at(addr: u16) -> Operand {
    Operand::Address { addr }
}

fn offset_from(base: u16, index: u16, access: Access) -> Operand {
    let addr = base.wrapping_add(index);
    let crosses_page = (base & 0xFF00) != (addr & 0xFF00);

    match access {
        Access::Read => {
            if crosses_page {
                Operand::AddressWithRead {
                    addr,
                    dummy_addr: (base & 0xFF00) | (addr & 0x00FF),
                }
            } else {
                Operand::Address { addr }
            }
        }
        Access::Write | Access::ReadModifyWrite => Operand::AddressWithRead {
            addr,
            dummy_addr: if crosses_page {
                (base & 0xFF00) | (addr & 0x00FF)
            } else {
                addr
            },
        },
    }
}

fn read_zp_u16(bus: &mut impl Bus, ptr: u8) -> u16 {
    let lo = bus.read(ptr as u16);
    let hi = bus.read(ptr.wrapping_add(1) as u16);
    u16::from_le_bytes([lo, hi])
}

impl CPU {
    pub(super) fn operand(&mut self, bus: &mut impl Bus, mode: Mode, access: Access) -> Operand {
        match mode {
            // Mode::Implied => Operand::None,
            Mode::Accumulator => Operand::Accumulator,
            Mode::Immediate => Operand::Immediate(self.fetch_u8(bus)),
            Mode::ZeroPage => at(self.fetch_u8(bus) as u16),
            Mode::ZeroPageX => {
                let base = self.fetch_u8(bus);
                bus.read(base as u16);
                at(base.wrapping_add(self.x) as u16)
            }
            Mode::ZeroPageY => {
                let base = self.fetch_u8(bus);
                bus.read(base as u16);
                at(base.wrapping_add(self.y) as u16)
            }
            // Mode::Relative => {
            //     let offset: i8 = self.fetch_u8(bus) as i8;
            //     offset_from(self.pc, offset as u16)
            // }
            Mode::Absolute => at(self.fetch_u16(bus)),
            Mode::AbsoluteX => offset_from(self.fetch_u16(bus), self.x as u16, access),
            Mode::AbsoluteY => offset_from(self.fetch_u16(bus), self.y as u16, access),
            Mode::Indirect => {
                let ptr = self.fetch_u16(bus);
                let lo = bus.read(ptr);
                let hi = bus.read(ptr & 0xFF00 | ptr.wrapping_add(1) & 0x00FF);
                at(u16::from_le_bytes([lo, hi]))
            }
            Mode::IndirectX => {
                let ptr = self.fetch_u8(bus);
                bus.read(ptr as u16);
                let value = ptr.wrapping_add(self.x);
                at(read_zp_u16(bus, value))
            }
            Mode::IndirectY => {
                let ptr = self.fetch_u8(bus);
                offset_from(read_zp_u16(bus, ptr), self.y as u16, access)
            }
        }
    }

    pub(super) fn load(&mut self, bus: &mut impl Bus, operand: Operand) -> u8 {
        match operand {
            Operand::Accumulator => self.a,
            Operand::Immediate(value) => value,
            Operand::Address { addr } => bus.read(addr),
            Operand::AddressWithRead { addr, dummy_addr } => {
                bus.read(dummy_addr);
                bus.read(addr)
            }
        }
    }

    pub(super) fn store(&mut self, bus: &mut impl Bus, operand: Operand, value: u8) {
        match operand {
            Operand::Accumulator => self.a = value,
            Operand::Address { addr } => bus.write(addr, value),
            Operand::AddressWithRead { addr, dummy_addr } => {
                bus.read(dummy_addr);
                bus.write(addr, value);
            }
            Operand::Immediate(_) => unreachable!("operand is not writable"),
        }
    }
}
