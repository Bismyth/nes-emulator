mod bus;
mod cartridge;
mod nes;
mod ppu;

use nes::Nes;
use std::fs;

fn main() -> Result<(), &'static str> {
    let rom_data = fs::read("roms/nestest.nes").map_err(|_| "failed to load nes file")?;
    let mut nes = Nes::new(&rom_data)?;

    nes.set_pc(0xC000);

    nes.step();
    nes.step();

    Ok(())
}
