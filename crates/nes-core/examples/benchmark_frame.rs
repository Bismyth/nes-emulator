use std::{env, error::Error, fs, time::Instant};

use nes_core::Nes;

const FRAMES: u32 = 300;

fn main() -> Result<(), Box<dyn Error>> {
    let mut args = env::args_os();
    let program = args.next().unwrap_or_default();
    let rom_path = match (args.next(), args.next()) {
        (Some(path), None) => path,
        _ => {
            return Err(format!("usage: {} <rom.nes>", program.to_string_lossy()).into());
        }
    };

    let rom = fs::read(&rom_path)?;
    let mut nes = Nes::new(&rom)?;
    nes.audio_output_enabled(false);
    nes.reset();

    let start = Instant::now();
    for _ in 0..FRAMES {
        while !nes.take_frame_ready() {
            nes.step();
        }
    }
    let elapsed = start.elapsed();

    println!("Frames: {FRAMES} (about 5 seconds of NTSC emulation)");
    println!("Total emulation time: {:.3} s", elapsed.as_secs_f64());
    println!(
        "Average frame time: {:.3} ms (headless; includes CPU, PPU and APU emulation)",
        elapsed.as_secs_f64() * 1_000.0 / f64::from(FRAMES)
    );

    Ok(())
}
