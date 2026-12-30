mod addressing;
mod cpu;
mod instructions;
mod memory;
mod opcode;
mod status;

pub use cpu::{Cpu, CpuState};

pub trait Bus {
    fn read(&mut self, addr: u16) -> u8;
    fn write(&mut self, addr: u16, value: u8);

    /// Reads a CPU cycle and reports whether it was halted by RDY.
    fn read_with_halt(&mut self, addr: u16) -> (u8, bool) {
        (self.read(addr), false)
    }

    fn irq_sample(&self) -> bool {
        false
    }
    fn nmi_sample(&self) -> bool {
        false
    }
    fn acknowledge_nmi(&mut self) {}
}
