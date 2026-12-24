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
}
