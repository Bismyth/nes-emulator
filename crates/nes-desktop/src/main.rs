use std::{fs, time::Duration};

mod audio;
mod controller;
mod fm2;
mod palette;

use minifb::{Scale, Window, WindowOptions};
use nes_core::{FRAME_HEIGHT, FRAME_WIDTH, Nes};

use crate::{audio::AudioOutput, controller::poll_keys, palette::get_palette};

use std::env;

fn main() -> Result<(), &'static str> {
    let mut rom_path = String::from("roms/nestest.nes");
    let mut fm2_path = None;

    let mut args = env::args().skip(1);

    let mut show_controller = false;
    let mut fast = false;

    while let Some(arg) = args.next() {
        match arg.as_str() {
            "--fm2" => fm2_path = Some(args.next().ok_or("--fm2 needs a file path")?),
            "--show-controller" => show_controller = true,
            "--fast" => fast = true,
            _ => rom_path = arg,
        }
    }

    if let Some(path) = &fm2_path {
        show_controller = true;
        if fm2::is_pal(path)? {
            return Err("PAL fm2 movies aren't supported");
        }
    }

    let mut movie = match &fm2_path {
        Some(path) => fm2::load(path)?,
        None => Vec::new(),
    }
    .into_iter();

    let rom_data = fs::read(rom_path).map_err(|_| "failed to load nes file")?;

    if let Some(path) = &fm2_path {
        fm2::verify_checksum(path, &rom_data)?;
    }

    let mut nes = Nes::new(&rom_data)?;
    if fast {
        nes.audio_output_enabled(false);
    }

    let width = usize::from(FRAME_WIDTH);
    let height = usize::from(FRAME_HEIGHT);
    let view_height = if show_controller {
        height + controller::PANEL_HEIGHT
    } else {
        height
    };

    nes.reset();

    let mut window = Window::new(
        "NES",
        width,
        view_height,
        WindowOptions {
            scale: Scale::X4,
            ..Default::default()
        },
    )
    .map_err(|_| "failed to open window")?;

    let audio = if fast {
        None
    } else {
        Some(AudioOutput::initialize(&mut nes)?)
    };

    let mut buffer = vec![0u32; width * view_height];

    let master_palette = get_palette("roms/palette.pal")?;

    window.set_target_fps(0); // turn off minifb's own limiter

    movie.next();
    let mut movie_playing = fm2_path.is_some();

    while window.is_open() {
        if let Some(audio) = &audio
            && audio.queued_samples() >= audio.target_buffer_len()
        {
            std::thread::sleep(Duration::from_millis(1));
            continue;
        }

        let keys = match movie.next() {
            Some(frame) => {
                if frame.reset {
                    nes.reset();
                }
                frame.keys
            }
            None => poll_keys(&window),
        };

        nes.set_keys(keys);
        while !nes.take_frame_ready() {
            nes.step();
        }

        if movie_playing && movie.len() == 0 {
            eprintln!("fm2 movie finished");
            movie_playing = false;
        }

        if let Some(audio) = &audio {
            audio.enqueue(nes.drain_samples());
        }

        for (out, &colour) in buffer.iter_mut().zip(nes.frame()) {
            *out = master_palette[colour as usize];
        }
        if show_controller {
            controller::draw(&mut buffer, width, height, keys);
        }

        window
            .update_with_buffer(&buffer, width, view_height)
            .map_err(|_| "failed to draw")?;
    }

    Ok(())
}
