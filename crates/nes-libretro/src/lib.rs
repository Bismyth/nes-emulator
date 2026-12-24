use libretro::{
    ContentContract, ControllerDevice, Core, GameInfo, InputPort, JoypadButton, PixelFormat,
    Runtime, SystemAvInfo, SystemInfo, fixed_system_av_info,
};
use nes_core::{FRAME_HEIGHT, FRAME_WIDTH, Nes};

const SAMPLE_RATE: u32 = 48_000;
const FPS: f64 = 1_789_773.0 * 3.0 / (341.0 * 262.0);
const BUTTONS: [JoypadButton; 8] = [
    JoypadButton::A,
    JoypadButton::B,
    JoypadButton::Select,
    JoypadButton::Start,
    JoypadButton::Up,
    JoypadButton::Down,
    JoypadButton::Left,
    JoypadButton::Right,
];

const PALETTE: [u32; 64] = [
    0x666666, 0x002a88, 0x1412a7, 0x3b00a4, 0x5c007e, 0x6e0040, 0x6c0600, 0x561d00, 0x333500,
    0x0b4800, 0x005200, 0x004f08, 0x00404d, 0x000000, 0x000000, 0x000000, 0xadadad, 0x155fd9,
    0x4240ff, 0x7527fe, 0xa01acc, 0xb71e7b, 0xb53120, 0x994e00, 0x6b6d00, 0x388700, 0x0c9300,
    0x008f32, 0x007c8d, 0x000000, 0x000000, 0x000000, 0xfffeff, 0x64b0ff, 0x9290ff, 0xc676ff,
    0xf36aff, 0xfe6ecc, 0xfe8170, 0xea9e22, 0xbcbe00, 0x88d800, 0x5ce430, 0x45e082, 0x48cdde,
    0x4f4f4f, 0x000000, 0x000000, 0xfffeff, 0xc0dfff, 0xd3d2ff, 0xe8c8ff, 0xfbc2ff, 0xfec4ea,
    0xfeccc5, 0xf7d8a5, 0xe4e594, 0xcfef96, 0xbdf4ab, 0xb3f3cc, 0xb5ebf2, 0xb8b8b8, 0x000000,
    0x000000,
];

struct NesLibretro {
    nes: Option<Nes>,
    pixels: Vec<u32>,
    controller_enabled: bool,
}

impl Default for NesLibretro {
    fn default() -> Self {
        Self {
            nes: None,
            pixels: vec![0; (FRAME_HEIGHT * FRAME_WIDTH) as usize],
            controller_enabled: true,
        }
    }
}

fn validate_rom(data: &[u8]) -> Result<(), &'static str> {
    let header = data
        .get(..16)
        .ok_or("ROM is shorter than its iNES header")?;
    if &header[..4] != b"NES\x1a" {
        return Err("invalid iNES signature");
    }
    if header[6] & 0x0c != 0 {
        return Err("trainers and four-screen mirroring are not supported");
    }
    if header[6] & 0xf0 != 0 || header[7] & 0xf0 != 0 {
        return Err("only mapper 0 is supported");
    }
    if !(1..=2).contains(&header[4]) || header[5] > 1 {
        return Err("unsupported mapper 0 PRG or CHR size");
    }
    let expected = 16 + usize::from(header[4]) * 16_384 + usize::from(header[5]) * 8_192;
    if data.len() < expected {
        return Err("ROM data is truncated");
    }
    Ok(())
}

fn controller_buttons(mut pressed: impl FnMut(JoypadButton) -> bool) -> u8 {
    BUTTONS
        .iter()
        .copied()
        .enumerate()
        .fold(0, |buttons, (bit, button)| {
            buttons | (u8::from(pressed(button)) << bit)
        })
}

impl Core for NesLibretro {
    fn system_info(&self) -> SystemInfo {
        let mut info = SystemInfo::new("nes-libretro", env!("CARGO_PKG_VERSION"));
        ContentContract::new("nes").apply_to_system_info(&mut info);
        info
    }

    fn av_info(&self) -> SystemAvInfo {
        fixed_system_av_info(
            FRAME_WIDTH as u32,
            FRAME_HEIGHT as u32,
            FPS,
            f64::from(SAMPLE_RATE),
        )
    }

    fn set_controller_port_device(&mut self, port: InputPort, device: ControllerDevice) {
        if port == InputPort::new(0) {
            self.controller_enabled = device == ControllerDevice::Joypad;
        }
    }

    fn load_game(&mut self, game: Option<GameInfo<'_>>, rt: &mut Runtime<'_>) -> bool {
        self.nes = None;
        let result = game
            .and_then(|game| game.data)
            .ok_or("frontend did not provide ROM data")
            .and_then(|data| {
                validate_rom(data)?;
                Nes::new(data)
            });
        let mut nes = match result {
            Ok(nes) => nes,
            Err(error) => {
                rt.logger().error(format!("nes-libretro: {error}"));
                return false;
            }
        };
        if !rt.environment().set_pixel_format(PixelFormat::Xrgb8888) {
            rt.logger()
                .error("nes-libretro: frontend rejected XRGB8888 video");
            return false;
        }
        nes.set_sample_rate(SAMPLE_RATE);
        nes.reset();
        self.nes = Some(nes);
        true
    }

    fn reset(&mut self) {
        if let Some(nes) = &mut self.nes {
            nes.reset();
        }
    }

    fn unload_game(&mut self) {
        self.nes = None;
    }

    fn run(&mut self, rt: &mut Runtime<'_>) {
        let Some(nes) = &mut self.nes else {
            rt.logger()
                .error("nes-libretro: cannot run without a loaded game");
            return;
        };

        rt.poll_input();
        let buttons = if self.controller_enabled {
            controller_buttons(|button| rt.joypad_pressed(0, button))
        } else {
            0
        };
        nes.set_keys(buttons);

        while !nes.take_frame_ready() {
            nes.step();
        }
        for (pixel, &colour) in self.pixels.iter_mut().zip(nes.frame()) {
            *pixel = PALETTE[usize::from(colour)];
        }
        let audio: Vec<[i16; 2]> = nes
            .drain_samples()
            .map(|sample| {
                let sample = (sample.clamp(-1.0, 1.0) * f32::from(i16::MAX)) as i16;
                [sample, sample]
            })
            .collect();
        rt.video_refresh_frame(
            &self.pixels,
            FRAME_WIDTH as u32,
            FRAME_HEIGHT as u32,
            FRAME_WIDTH as usize * size_of::<u32>(),
        );
        let written = rt.audio_sample_batch(&audio);
        if written < audio.len() {
            rt.logger().warn(format!(
                "nes-libretro: frontend accepted {written} of {} audio frames",
                audio.len()
            ));
        }
    }
}

libretro::export_core!(NesLibretro::default());
