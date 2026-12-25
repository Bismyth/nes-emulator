use std::{fs, time::Duration};

mod audio;
mod controller;
mod palette;

use minifb::{Scale, Window, WindowOptions};
use nes_core::{FRAME_HEIGHT, FRAME_WIDTH, Nes};

use crate::{audio::AudioOutput, controller::poll_keys, palette::get_palette};

use std::env;

fn main() -> Result<(), &'static str> {
    let args: Vec<String> = env::args().collect();

    let rom_path = if args.len() > 1 {
        &args[1]
    } else {
        "roms/nestest.nes"
    };

    let rom_data = fs::read(rom_path).map_err(|_| "failed to load nes file")?;
    let mut nes = Nes::new(&rom_data)?;
    let width = usize::from(FRAME_WIDTH);
    let height = usize::from(FRAME_HEIGHT);

    nes.reset();

    let mut window = Window::new(
        "NES",
        width,
        height,
        WindowOptions {
            scale: Scale::X4,
            ..Default::default()
        },
    )
    .map_err(|_| "failed to open window")?;

    let audio = AudioOutput::initialize(&mut nes)?;

    let mut buffer = vec![0u32; width * height];

    let master_palette = get_palette("roms/palette.pal")?;

    window.set_target_fps(0); // turn off minifb's own limiter
    let target = audio.target_buffer_len();

    while window.is_open() {
        if audio.queued_samples() >= target {
            std::thread::sleep(Duration::from_millis(1));
            continue;
        }

        nes.set_keys(poll_keys(&window));
        while !nes.take_frame_ready() {
            nes.step();
        }

        audio.enqueue(nes.drain_samples());

        for (out, &colour) in buffer.iter_mut().zip(nes.frame()) {
            *out = master_palette[colour as usize];
        }
        window
            .update_with_buffer(&buffer, width, height)
            .map_err(|_| "failed to draw")?;
    }

    Ok(())
}
