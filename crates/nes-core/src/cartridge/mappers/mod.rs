mod m0;
mod m1;
mod m2;
mod m3;
mod m4;

use crate::cartridge::{
    CartridgeData,
    header::{INESHeader, Mirroring},
};
use m0::Mapper0;
use m1::Mapper1;
use m2::Mapper2;
use m3::Mapper3;
use m4::Mapper4;

pub trait Mapper: Send {
    fn cpu_read(&mut self, addr: u16) -> Option<u8>;
    fn cpu_write(&mut self, addr: u16, value: u8);
    fn ppu_read(&mut self, addr: u16, vram: &mut [u8; 0x800]) -> Option<u8>;
    fn ppu_write(&mut self, addr: u16, value: u8, vram: &mut [u8; 0x800]);
    fn clock_scanline(&mut self) {}
    fn irq_pending(&self) -> bool {
        false
    }
}

fn mirror(addr: u16, header: &INESHeader) -> usize {
    let addr = addr as usize;
    let table = match header.mirroring {
        Mirroring::Vertical => (addr >> 10) & 1,
        Mirroring::Horizontal => (addr >> 11) & 1,
    };
    (table << 10) | (addr & 0x03FF)
}

pub fn get_mapper(data: CartridgeData) -> Result<Box<dyn Mapper>, &'static str> {
    match data.header.mapper {
        0 => Ok(Box::new(Mapper0::new(data)?)),
        1 => Ok(Box::new(Mapper1::new(data)?)),
        2 => Ok(Box::new(Mapper2::new(data)?)),
        3 => Ok(Box::new(Mapper3::new(data)?)),
        4 => Ok(Box::new(Mapper4::new(data)?)),
        _ => {
            println!("wanted mapper: {}", data.header.mapper);
            Err("unsupported mapper")
        }
    }
}
