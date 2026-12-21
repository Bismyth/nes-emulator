use super::bus::CpuBus;
use super::cartridge::Cartridge;
use mos6502::CPU;
pub struct Nes {
    pub ram: [u8; 0x800],
    pub cartridge: Option<Cartridge>,
    cpu: CPU,
}

impl Nes {
    pub fn new() -> Self {
        Self {
            ram: [0; 0x800],
            cartridge: None,
            cpu: CPU::default(),
        }
    }

    pub fn load_cartridge(&mut self, data: &[u8]) -> Result<(), &'static str> {
        self.cartridge = Some(Cartridge::new(data)?);
        Ok(())
    }

    pub fn set_pc(&mut self, addr: u16) {
        self.cpu.set_pc(addr);
    }

    pub fn step(&mut self) {
        let mut bus = CpuBus::new(&mut self.ram, self.cartridge.as_mut());
        self.cpu.step(&mut bus);
    }
}
