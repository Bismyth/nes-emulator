pub trait Bus {
    fn read(&mut self, addr: u16) -> u8;
    fn write(&mut self, addr: u16, value: u8);
}

mod instructions;
mod opcode;

#[derive(Clone, Copy, Debug)]
pub enum Mode {
    Implied,
    Accumulator,
    Immediate,
    ZeroPage,
    ZeroPageX,
    ZeroPageY,
    Relative,
    Absolute,
    AbsoluteX,
    AbsoluteY,
    Indirect,
    IndirectX,
    IndirectY,
}

#[derive(Clone, Copy, Debug)]
pub enum Operand {
    None,
    Accumulator,
    Immediate(u8),
    Address {
        addr: u16,
        page_crossed: bool,
        dummy_addr: Option<u16>,
    },
}

#[derive(Default)]
pub struct CPU {
    pc: u16,
    sp: u8,
    a: u8,
    x: u8,
    y: u8,

    zero: bool,
    negative: bool,
    carry: bool,
    overflow: bool,
    decimal: bool,
    interupt_disable: bool,
}

fn at(addr: u16) -> Operand {
    Operand::Address {
        addr,
        page_crossed: false,
        dummy_addr: None,
    }
}

fn offset_from(base: u16, index: u16) -> Operand {
    let addr = base.wrapping_add(index);
    Operand::Address {
        addr,
        page_crossed: (base & 0xFF00) != (addr & 0xFF00),
        dummy_addr: Some((base & 0xFF00) | (addr & 0x00FF)),
    }
}

fn read_zp_u16(bus: &mut impl Bus, ptr: u8) -> u16 {
    let lo = bus.read(ptr as u16);
    let hi = bus.read(ptr.wrapping_add(1) as u16);
    u16::from_le_bytes([lo, hi])
}

impl CPU {
    fn fetch_u8(&mut self, bus: &mut impl Bus) -> u8 {
        let value = bus.read(self.pc);
        self.pc = self.pc.wrapping_add(1);
        value
    }

    fn fetch_u16(&mut self, bus: &mut impl Bus) -> u16 {
        let lo = self.fetch_u8(bus);
        let hi = self.fetch_u8(bus);
        u16::from_le_bytes([lo, hi])
    }

    fn stack_pointer(&self) -> u16 {
        0x0100 | (self.sp as u16)
    }

    fn push_u8(&mut self, bus: &mut impl Bus, value: u8) {
        bus.write(self.stack_pointer(), value);
        self.sp = self.sp.wrapping_sub(1);
    }

    fn pop_u8(&mut self, bus: &mut impl Bus) -> u8 {
        self.sp = self.sp.wrapping_add(1);
        bus.read(self.stack_pointer())
    }

    fn push_u16(&mut self, bus: &mut impl Bus, value: u16) {
        self.push_u8(bus, (value >> 8) as u8);
        self.push_u8(bus, value as u8);
    }

    fn pop_u16(&mut self, bus: &mut impl Bus) -> u16 {
        let lo = self.pop_u8(bus);
        let hi = self.pop_u8(bus);
        u16::from_le_bytes([lo, hi])
    }

    pub fn operand(&mut self, bus: &mut impl Bus, mode: Mode) -> Operand {
        match mode {
            Mode::Implied => Operand::None,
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
            Mode::Relative => {
                let offset: i8 = self.fetch_u8(bus) as i8;
                offset_from(self.pc, offset as u16)
            }
            Mode::Absolute => at(self.fetch_u16(bus)),
            Mode::AbsoluteX => offset_from(self.fetch_u16(bus), self.x as u16),
            Mode::AbsoluteY => offset_from(self.fetch_u16(bus), self.y as u16),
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
                offset_from(read_zp_u16(bus, ptr), self.y as u16)
            }
        }
    }

    pub fn load(&mut self, bus: &mut impl Bus, operand: Operand) -> u8 {
        match operand {
            Operand::Accumulator => self.a,
            Operand::Immediate(value) => value,
            Operand::Address {
                addr,
                page_crossed,
                dummy_addr,
            } => {
                if page_crossed && let Some(dummy_addr) = dummy_addr {
                    bus.read(dummy_addr);
                }
                bus.read(addr)
            }
            Operand::None => unreachable!("instruction has no opperand"),
        }
    }

    pub fn store(&mut self, bus: &mut impl Bus, operand: Operand, value: u8) {
        match operand {
            Operand::Accumulator => self.a = value,
            Operand::Address {
                addr, dummy_addr, ..
            } => {
                if let Some(dummy_addr) = dummy_addr {
                    bus.read(dummy_addr);
                }
                bus.write(addr, value);
            }
            Operand::None | Operand::Immediate(_) => unreachable!("operand is not writable"),
        }
    }

    pub fn set_pc(&mut self, addr: u16) {
        self.pc = addr
    }

    pub fn trace(&self, cycles: usize) -> String {
        format!(
            "{:04X} A:{:02X} X:{:02X} Y:{:02X} P:{:02X} SP:{:02X} CYC:{}",
            self.pc,
            self.a,
            self.x,
            self.y,
            self.status(false),
            self.sp,
            cycles,
        )
    }

    pub fn status(&self, brk: bool) -> u8 {
        (self.negative as u8) << 7
            | (self.overflow as u8) << 6
            | 1 << 5
            | (brk as u8) << 4
            | (self.decimal as u8) << 3
            | (self.interupt_disable as u8) << 2
            | (self.zero as u8) << 1
            | self.carry as u8
    }

    pub fn set_status(&mut self, p: u8) {
        self.negative = p & 0x80 != 0;
        self.overflow = p & 0x40 != 0;
        self.decimal = p & 0x08 != 0;
        self.interupt_disable = p & 0x04 != 0;
        self.zero = p & 0x02 != 0;
        self.carry = p & 0x01 != 0;
    }

    pub fn set_nz_flag(&mut self, value: u8) {
        self.zero = value == 0;
        self.negative = value & 0x80 != 0;
    }

    pub fn branch(&mut self, bus: &mut impl Bus, taken: bool) {
        let offset = self.fetch_u8(bus) as i8;
        if !taken {
            return;
        }

        bus.read(self.pc);

        let target = self.pc.wrapping_add(offset as u16);

        let unfixed = (self.pc & 0xFF00) | (target & 0x00FF);
        if unfixed != target {
            bus.read(unfixed);
        }
        self.pc = target;
    }

    pub fn reset(&mut self, bus: &mut impl Bus) {
        bus.read(self.pc);
        bus.read(self.pc);

        for _ in 0..3 {
            bus.read(0x0100 | self.sp as u16);
            self.sp = self.sp.wrapping_sub(1);
        }

        self.interupt_disable = true;

        self.pc = 0xFFFC;
        self.pc = self.fetch_u16(bus);
    }
}
