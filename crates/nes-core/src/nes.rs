use super::bus::CpuBus;
use super::cartridge::Cartridge;
use super::ppu::Ppu;
use mos6502::Cpu;

pub struct Nes {
    pub ram: [u8; 0x800],
    pub vram: [u8; 0x800],
    pub cartridge: Cartridge,
    cpu: Cpu,
    ppu: Ppu,
}

impl Nes {
    pub fn new(data: &[u8]) -> Result<Self, &'static str> {
        Ok(Self {
            ram: [0; 0x800],
            vram: [0; 0x800],
            cartridge: Cartridge::new(data)?,
            cpu: Cpu::default(),
            ppu: Ppu::default(),
        })
    }

    pub fn set_pc(&mut self, addr: u16) {
        self.cpu.set_pc(addr);
    }

    pub fn step(&mut self) {
        let mut bus = CpuBus::new(
            &mut self.ram,
            &mut self.cartridge,
            &mut self.ppu,
            &mut self.vram,
        );
        self.cpu.step(&mut bus);
    }
}
