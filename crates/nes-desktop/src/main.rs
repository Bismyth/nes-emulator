use std::fs;

mod controller;
mod palette;

use minifb::{Scale, Window, WindowOptions};
use nes_core::Nes;

use crate::{controller::poll_keys, palette::get_palette};

fn main() -> Result<(), &'static str> {
    let rom_data =
        fs::read("roms/Donkey Kong (Japan).nes").map_err(|_| "failed to load nes file")?;
    let mut nes = Nes::new(&rom_data)?;

    nes.reset();

    for _ in 0..300_000 {
        nes.step();
    }

    let mut window = Window::new(
        "NES",
        256,
        240,
        WindowOptions {
            scale: Scale::X4,
            ..Default::default()
        },
    )
    .map_err(|_| "failed to open window")?;
    window.set_target_fps(60);

    let mut buffer = vec![0u32; 256 * 240];

    let master_palette = get_palette("roms/palette.pal")?;

    while window.is_open() {
        nes.set_keys(poll_keys(&window));

        while !nes.take_frame_ready() {
            nes.step();
        }
        for (out, &colour) in buffer.iter_mut().zip(nes.frame()) {
            *out = master_palette[colour as usize];
        }
        window
            .update_with_buffer(&buffer, 256, 240)
            .map_err(|_| "failed to draw")?;
    }

    Ok(())
}
