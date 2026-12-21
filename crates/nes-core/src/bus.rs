use crate::cartridge::Cartridge;
use mos6502::Bus;

pub(crate) struct CpuBus<'a> {
    ram: &'a mut [u8; 0x800],
    cartridge: Option<&'a mut Cartridge>,
}

impl<'a> CpuBus<'a> {
    pub(crate) fn new(ram: &'a mut [u8; 0x800], cartridge: Option<&'a mut Cartridge>) -> Self {
        Self { ram, cartridge }
    }
}

impl CpuBus<'_> {
    fn tick(&mut self) {}
}

impl Bus for CpuBus<'_> {
    fn read(&mut self, addr: u16) -> u8 {
        self.tick();
        match addr {
            0x0000..=0x1FFF => self.ram[(addr & 0x07FF) as usize],
            0x8000..=0xFFFF => {
                if let Some(c) = self.cartridge.as_deref_mut() {
                    c.read_prg_byte(addr)
                } else {
                    0
                }
            }
            _ => 0,
        }
    }

    fn write(&mut self, addr: u16, value: u8) {
        println!("addr: {}, value: {}", addr, value)
    }
}
