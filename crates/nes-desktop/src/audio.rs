use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};
use nes_core::Nes;
use std::{
    collections::VecDeque,
    sync::{Arc, Mutex},
};

pub struct AudioOutput {
    _stream: cpal::Stream,
    queue: Arc<Mutex<VecDeque<f32>>>,
    target_buffer_len: usize,
}

impl AudioOutput {
    pub fn initialize(nes: &mut Nes) -> Result<Self, &'static str> {
        let device = cpal::default_host()
            .default_output_device()
            .ok_or("no audio device")?;
        let config = device
            .default_output_config()
            .map_err(|_| "no audio device")?;

        let channels = config.channels();
        let rate = config.sample_rate();
        nes.set_sample_rate(rate);

        let queue = Arc::new(Mutex::new(VecDeque::<f32>::new()));
        let consumer = Arc::clone(&queue);
        let fade_samples = (rate as usize / 100).max(1);
        let mut fade_remaining = fade_samples;
        let stream = device
            .build_output_stream(
                config.config(),
                move |out: &mut [f32], _| {
                    let mut queue = consumer.lock().unwrap();
                    for frame in out.chunks_mut(channels as usize) {
                        if let Some(sample) = queue.pop_front() {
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

        Ok(Self {
            _stream: stream,
            queue,
            target_buffer_len: rate as usize / 20,
        })
    }

    pub fn target_buffer_len(&self) -> usize {
        self.target_buffer_len
    }

    pub fn queued_samples(&self) -> usize {
        self.queue.lock().unwrap().len()
    }

    pub fn enqueue(&self, samples: impl Iterator<Item = f32>) {
        self.queue.lock().unwrap().extend(samples);
    }
}
