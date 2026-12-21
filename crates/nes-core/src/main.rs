use std::fs;

mod bus;
mod cartridge;
mod nes;

use nes::Nes;

fn main() -> Result<(), &'static str> {
    let mut nes = Nes::new();

    let rom_data = fs::read("roms/nestest.nes").map_err(|_| "failed to load nes file")?;

    nes.load_cartridge(&rom_data)?;

    nes.set_pc(0xC000);

    nes.step();
    nes.step();

    Ok(())
}
