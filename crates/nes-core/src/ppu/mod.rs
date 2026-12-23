#[derive(Default)]
pub struct Ppu {}

pub trait Bus {
    fn read(&mut self, addr: u16) -> u8;
    fn write(&mut self, addr: u16, value: u8);
}

impl Ppu {
    pub fn read(&mut self, addr: u16) -> u8 {
        addr as u8
    }

    pub fn write(&mut self, addr: u16, value: u8) {}

    pub fn tick(&mut self, bus: &mut impl Bus) {}
}
