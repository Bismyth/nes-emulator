use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};
use std::{
    collections::VecDeque,
    fs,
    sync::{Arc, Mutex},
    time::Duration,
};

mod controller;
mod palette;

use minifb::{Scale, Window, WindowOptions};
use nes_core::Nes;

use crate::{controller::poll_keys, palette::get_palette};

fn main() -> Result<(), &'static str> {
    let rom_data = fs::read("roms/AccuracyCoin.nes").map_err(|_| "failed to load nes file")?;
    let mut nes = Nes::new(&rom_data)?;

    nes.reset();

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

    let device = cpal::default_host()
        .default_output_device()
        .expect("no audio device");
    let config: cpal::SupportedStreamConfig = device
        .default_output_config()
        .map_err(|_| "no audio device")?;

    let channels = config.channels();
    let rate = config.sample_rate();
    nes.set_sample_rate(rate);

    let queue = Arc::new(Mutex::new(VecDeque::<f32>::new()));
    let consumer = queue.clone();
    let stream_config = config.config();
    let fade_samples = (rate as usize / 100).max(1);
    let mut fade_remaining = fade_samples;
    let stream = device
        .build_output_stream(
            stream_config,
            move |out: &mut [f32], _| {
                let mut q = consumer.lock().unwrap();
                for frame in out.chunks_mut(channels as usize) {
                    if let Some(sample) = q.pop_front() {
                        let gain = 1.0 - fade_remaining as f32 / fade_samples as f32;
                        frame.fill(sample * gain);
                        fade_remaining = fade_remaining.saturating_sub(1);
                    } else {
                        frame.fill(0.0);
                    }
                }
            },
            |err| eprintln!("audio error: {err}"),
            None,
        )
        .map_err(|_| "failed to build audio stream")?;
    stream.play().map_err(|_| "failed to start audio stream")?;

    let mut buffer = vec![0u32; 256 * 240];

    let master_palette = get_palette("roms/palette.pal")?;

    window.set_target_fps(0); // turn off minifb's own limiter
    let target = rate as usize / 20; // about 50 ms of audio

    while window.is_open() {
        if queue.lock().unwrap().len() >= target {
            std::thread::sleep(Duration::from_millis(1));
            continue;
        }

        nes.set_keys(poll_keys(&window));
        while !nes.take_frame_ready() {
            nes.step();
        }

        queue.lock().unwrap().extend(nes.drain_samples());

        for (out, &colour) in buffer.iter_mut().zip(nes.frame()) {
            *out = master_palette[colour as usize];
        }
        window
            .update_with_buffer(&buffer, 256, 240)
            .map_err(|_| "failed to draw")?;
    }

    Ok(())
}
