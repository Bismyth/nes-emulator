use super::Bus;

#[derive(Default)]
pub struct CPU {
    pub(crate) pc: u16,
    pub(crate) sp: u8,
    pub(crate) a: u8,
    pub(crate) x: u8,
    pub(crate) y: u8,

    pub(crate) status: Status,
}

#[derive(Default)]
pub(crate) struct Status {
    pub zero: bool,
    pub negative: bool,
    pub carry: bool,
    pub overflow: bool,
    pub decimal: bool,
    pub interupt_disable: bool,
}

impl CPU {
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
        bus.read(self.pc);
        bus.read(self.pc);

        for _ in 0..3 {
            bus.read(0x0100 | self.sp as u16);
            self.sp = self.sp.wrapping_sub(1);
        }

        self.status.interupt_disable = true;

        self.pc = 0xFFFC;
        self.pc = self.fetch_u16(bus);
    }
}
