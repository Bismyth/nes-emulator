use super::Bus;

#[derive(Default)]
pub struct Cpu {
    pub(crate) pc: u16,
    pub(crate) sp: u8,
    pub(crate) a: u8,
    pub(crate) x: u8,
    pub(crate) y: u8,

    pub(crate) poll_now: bool,
    pub(crate) poll_prev: bool,
    pub(crate) interrupt_pending: bool,

    pub(crate) status: Status,
}

#[derive(Default)]
pub(crate) struct Status {
    pub zero: bool,
    pub negative: bool,
    pub carry: bool,
    pub overflow: bool,
    pub decimal: bool,
    pub interrupt_disable: bool,
}

pub(crate) const STACK_BASE: u16 = 0x0100;
pub(crate) const NMI_VECTOR: u16 = 0xFFFA;
pub(crate) const IRQ_VECTOR: u16 = 0xFFFE;
pub(crate) const RESET_VECTOR: u16 = 0xFFFC;

pub struct CpuState {
    pub pc: u16,
    pub sp: u8,
    pub a: u8,
    pub x: u8,
    pub y: u8,
    pub p: u8,
}

impl Cpu {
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

    pub fn reset(&mut self, bus: &mut impl Bus) {
        self.read(bus, self.pc);
        self.read(bus, self.pc);

        for _ in 0..3 {
            bus.read(self.stack_pointer());
            self.sp = self.sp.wrapping_sub(1);
        }

        self.status.interrupt_disable = true;

        self.pc = RESET_VECTOR;
        self.pc = self.fetch_u16(bus);
    }

    pub fn nmi(&mut self, bus: &mut impl Bus) {
        bus.read(self.pc);
        bus.read(self.pc);
        self.interrupt(bus, NMI_VECTOR, false);
    }

    pub fn irq(&mut self, bus: &mut impl Bus) -> bool {
        if self.status.interrupt_disable {
            return false;
        }
        bus.read(self.pc);
        bus.read(self.pc);
        self.interrupt(bus, IRQ_VECTOR, false);
        true
    }

    pub(crate) fn interrupt(&mut self, bus: &mut impl Bus, mut vector: u16, brk: bool) {
        self.push_u16(bus, self.pc);
        if bus.nmi_sample() {
            bus.acknowledge_nmi();
            vector = NMI_VECTOR;
        }
        self.push_u8(bus, self.status(brk));
        self.status.interrupt_disable = true;
        let lo = bus.read(vector);
        let hi = bus.read(vector + 1);
        self.pc = u16::from_le_bytes([lo, hi]);
        self.poll_now = false;
        self.poll_prev = false;
    }

    pub fn get_state(&self) -> CpuState {
        CpuState {
            pc: self.pc,
            sp: self.sp,
            a: self.a,
            x: self.x,
            y: self.y,
            p: self.status(true),
        }
    }

    pub(crate) fn read_with_halt(&mut self, bus: &mut impl Bus, addr: u16) -> (u8, bool) {
        let value = bus.read_with_halt(addr);
        self.sample(bus);
        value
    }

    pub(crate) fn read(&mut self, bus: &mut impl Bus, addr: u16) -> u8 {
        let value = bus.read(addr);
        self.sample(bus);
        value
    }

    pub(crate) fn write(&mut self, bus: &mut impl Bus, addr: u16, value: u8) {
        bus.write(addr, value);
        self.sample(bus);
    }

    fn sample(&mut self, bus: &impl Bus) {
        self.poll_prev = self.poll_now;
        self.poll_now = bus.nmi_sample() || (!self.status.interrupt_disable && bus.irq_sample());
    }

    pub fn set_state(&mut self, state: &CpuState) {
        self.pc = state.pc;
        self.sp = state.sp;
        self.a = state.a;
        self.x = state.x;
        self.y = state.y;
        self.set_status(state.p);
    }
}
