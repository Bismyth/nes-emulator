const CPU_HZ: u32 = 1_789_773; // NTSC

const DUTY: [[u8; 8]; 4] = [
    [0, 1, 0, 0, 0, 0, 0, 0], // 12.5%
    [0, 1, 1, 0, 0, 0, 0, 0], // 25%
    [0, 1, 1, 1, 1, 0, 0, 0], // 50%
    [1, 0, 0, 1, 1, 1, 1, 1], // 25% inverted
];

const LENGTH: [u8; 32] = [
    10, 254, 20, 2, 40, 4, 80, 6, 160, 8, 60, 10, 14, 12, 26, 14, 12, 16, 24, 18, 48, 20, 96, 22,
    192, 24, 72, 26, 16, 28, 32, 30,
];

#[derive(Default)]
struct Pulse {
    enabled: bool,
    duty: usize,
    volume: u8,
    period: u16,
    timer: u16,
    step: usize,
    halt: bool,
    length: u8,
    constant_volume: bool,
    start: bool,
    divider: u8,
    decay: u8,
    sweep_enabled: bool,
    sweep_period: u8,
    sweep_negate: bool,
    sweep_shift: u8,
    sweep_reload: bool,
    sweep_divider: u8,
    is_pulse2: bool,
}

impl Pulse {
    fn tick(&mut self) {
        if self.timer == 0 {
            self.timer = self.period;
            self.step = (self.step + 1) % 8;
        } else {
            self.timer -= 1;
        }
    }

    fn sweep_target(&self) -> u16 {
        let change = self.period >> self.sweep_shift;
        if !self.sweep_negate {
            self.period + change
        } else if self.is_pulse2 {
            self.period.saturating_sub(change)
        } else {
            self.period.saturating_sub(change + 1)
        }
    }

    fn sweep_muting(&self) -> bool {
        self.period < 8 || self.sweep_target() > 0x7FF
    }

    fn clock_sweep(&mut self) {
        if self.sweep_divider == 0
            && self.sweep_enabled
            && self.sweep_shift > 0
            && !self.sweep_muting()
        {
            self.period = self.sweep_target();
        }

        if self.sweep_divider == 0 || self.sweep_reload {
            self.sweep_divider = self.sweep_period;
            self.sweep_reload = false;
        } else {
            self.sweep_divider -= 1;
        }
    }

    fn output(&self) -> u8 {
        if !self.enabled || self.length == 0 || self.period < 8 {
            return 0;
        }
        let volume = if self.constant_volume {
            self.volume
        } else {
            self.decay
        };
        DUTY[self.duty][self.step] * volume
    }

    fn clock_length(&mut self) {
        if !self.halt && self.length > 0 {
            self.length -= 1;
        }
    }

    fn clock_envelope(&mut self) {
        if self.start {
            self.start = false;
            self.decay = 15;
            self.divider = self.volume;
        } else if self.divider > 0 {
            self.divider -= 1;
        } else {
            self.divider = self.volume;
            if self.decay > 0 {
                self.decay -= 1;
            } else if self.halt {
                self.decay = 15;
            }
        }
    }

    fn write(&mut self, reg: u16, value: u8) {
        match reg {
            0 => {
                self.duty = (value >> 6) as usize;
                self.volume = value & 0x0F;
                self.halt = value & 0x20 != 0;
                self.constant_volume = value & 0x10 != 0;
            }
            1 => {
                self.sweep_enabled = value & 0x80 != 0;
                self.sweep_period = (value >> 4) & 0x07;
                self.sweep_negate = value & 0x08 != 0;
                self.sweep_shift = value & 0x07;
                self.sweep_reload = true;
            }
            2 => self.period = (self.period & 0x700) | value as u16,
            3 => {
                self.period = (self.period & 0x0FF) | ((value as u16 & 0x07) << 8);
                self.step = 0;
                self.start = true;
                if self.enabled {
                    self.length = LENGTH[(value >> 3) as usize];
                }
            }
            _ => {}
        }
    }
    fn set_enabled(&mut self, enabled: bool) {
        self.enabled = enabled;
        if !enabled {
            self.length = 0;
        }
    }
}

const T_SEQUENCE: [u8; 32] = [
    15, 14, 13, 12, 11, 10, 9, 8, 7, 6, 5, 4, 3, 2, 1, 0, 0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12,
    13, 14, 15,
];

#[derive(Default)]
struct Triangle {
    enabled: bool,
    period: u16,
    timer: u16,
    step: u8,
    length: u8,
    halt: bool,
    linear: u8,
    linear_reload_value: u8,
    linear_reload: bool,
}

impl Triangle {
    fn tick(&mut self) {
        if self.timer == 0 {
            self.timer = self.period;
            if self.length > 0 && self.linear > 0 {
                self.step = (self.step + 1) % 32;
            }
        } else {
            self.timer -= 1;
        }
    }

    fn write(&mut self, reg: u16, value: u8) {
        match reg {
            0 => {
                self.halt = (value >> 7) != 0;
                self.linear_reload_value = value & 0x7F;
            }
            2 => self.period = (self.period & 0x700) | value as u16,
            3 => {
                self.period = (self.period & 0x0FF) | (u16::from(value & 7) << 8);
                self.linear_reload = true;
                if self.enabled {
                    self.length = LENGTH[(value >> 3) as usize];
                }
            }
            _ => {}
        }
    }

    fn clock_linear(&mut self) {
        if self.linear_reload {
            self.linear = self.linear_reload_value;
        } else if self.linear > 0 {
            self.linear -= 1;
        }

        if !self.halt {
            self.linear_reload = false;
        }
    }

    fn clock_length(&mut self) {
        if !self.halt && self.length > 0 {
            self.length -= 1;
        }
    }

    fn set_enabled(&mut self, enabled: bool) {
        self.enabled = enabled;
        if !enabled {
            self.length = 0;
        }
    }

    fn output(&self) -> u8 {
        T_SEQUENCE[self.step as usize]
    }
}

const NOISE_PERIOD: [u16; 16] = [
    4, 8, 16, 32, 64, 96, 128, 160, 202, 254, 380, 508, 762, 1016, 2034, 4068,
];

struct Noise {
    enabled: bool,
    length: u8,
    halt: bool,
    volume: u8,
    constant_volume: bool,
    start: bool,
    divider: u8,
    decay: u8,
    mode: bool,
    timer: u16,
    period: u16,
    shift: u16,
}

impl Default for Noise {
    fn default() -> Self {
        Noise {
            enabled: false,
            length: 0,
            halt: false,
            volume: 0,
            constant_volume: false,
            start: false,
            divider: 0,
            decay: 0,
            mode: false,
            timer: 0,
            period: NOISE_PERIOD[0],
            shift: 1,
        }
    }
}

impl Noise {
    fn clock_envelope(&mut self) {
        if self.start {
            self.start = false;
            self.decay = 15;
            self.divider = self.volume;
        } else if self.divider > 0 {
            self.divider -= 1;
        } else {
            self.divider = self.volume;
            if self.decay > 0 {
                self.decay -= 1;
            } else if self.halt {
                self.decay = 15;
            }
        }
    }

    fn clock_length(&mut self) {
        if !self.halt && self.length > 0 {
            self.length -= 1;
        }
    }

    fn set_enabled(&mut self, enabled: bool) {
        self.enabled = enabled;
        if !enabled {
            self.length = 0;
        }
    }

    fn write(&mut self, reg: u16, value: u8) {
        match reg {
            0 => {
                self.halt = (value & (1 << 5)) != 0;
                self.constant_volume = (value & (1 << 4)) != 0;
                self.volume = value & 0xF;
            }
            2 => {
                self.mode = value & (1 << 7) != 0;
                self.period = NOISE_PERIOD[(value & 0xF) as usize];
            }
            3 => {
                self.start = true;
                if self.enabled {
                    self.length = LENGTH[(value >> 3) as usize];
                }
            }
            _ => {}
        }
    }

    fn tick(&mut self) {
        if self.timer > 0 {
            self.timer -= 1;
        } else {
            self.timer = self.period - 1;
            let tap = if self.mode { 6 } else { 1 };
            let feedback = (self.shift ^ (self.shift >> tap)) & 1;
            self.shift = (self.shift >> 1) | (feedback << 14);
        }
    }

    fn output(&mut self) -> u8 {
        if self.length == 0 || self.shift & 1 != 0 {
            return 0;
        }
        if self.constant_volume {
            self.volume
        } else {
            self.decay
        }
    }
}

#[derive(Default)]
pub struct Apu {
    pub sample_rate: u32,
    acc: u32,
    pub samples: Vec<f32>,
    odd_cycle: bool,
    pulses: [Pulse; 2],
    triangle: Triangle,
    noise: Noise,
    frame_counter: u32,
    mix_sum: f32,
    mix_ticks: u32,
    previous_input: f32,
    previous_output: f32,
}

impl Apu {
    pub fn new() -> Self {
        let mut apu = Self::default();
        apu.pulses[1].is_pulse2 = true;
        apu
    }

    pub fn tick(&mut self) {
        if self.odd_cycle {
            for p in &mut self.pulses {
                p.tick();
            }
        }
        self.triangle.tick();
        self.noise.tick();

        self.odd_cycle = !self.odd_cycle;
        self.frame_counter += 1;

        match self.frame_counter {
            7457 | 22371 => self.quarter_frame(),
            14913 | 29829 => {
                self.quarter_frame();
                self.half_frame()
            }
            29830 => self.frame_counter = 0,
            _ => {}
        }

        let pulse = self.pulses[0].output() + self.pulses[1].output();

        self.mix_sum += 0.00752 * pulse as f32;
        self.mix_sum += 0.00851 * self.triangle.output() as f32;
        self.mix_sum += 0.00494 * self.noise.output() as f32;

        self.mix_ticks += 1;

        self.acc += self.sample_rate;
        if self.acc >= CPU_HZ {
            self.acc -= CPU_HZ;
            let input = self.mix_sum / self.mix_ticks as f32;
            self.mix_sum = 0.0;
            self.mix_ticks = 0;

            let alpha = self.sample_rate as f32
                / (self.sample_rate as f32 + 2.0 * std::f32::consts::PI * 90.0);
            let output = alpha * (self.previous_output + input - self.previous_input);
            self.previous_input = input;
            self.previous_output = output;

            self.samples.push(output);
        }
    }

    fn quarter_frame(&mut self) {
        for p in &mut self.pulses {
            p.clock_envelope();
        }
        self.triangle.clock_linear();
        self.noise.clock_envelope();
    }

    fn half_frame(&mut self) {
        for p in &mut self.pulses {
            p.clock_length();
            p.clock_sweep();
        }
        self.triangle.clock_length();
        self.noise.clock_length();
    }

    pub fn write(&mut self, addr: u16, value: u8) {
        match addr {
            0x4000..=0x4007 => {
                let channel = ((addr >> 2) & 1) as usize;
                self.pulses[channel].write(addr & 3, value);
            }
            0x4008..=0x400B => {
                self.triangle.write(addr & 3, value);
            }
            0x400C..=0x400F => {
                self.noise.write(addr & 3, value);
            }
            0x4015 => {
                for (i, p) in self.pulses.iter_mut().enumerate() {
                    p.set_enabled(value & (1 << i) != 0);
                }
                self.triangle.set_enabled(value & 0x04 != 0);
                self.noise.set_enabled(value & 0x08 != 0);
            }
            _ => {}
        }
    }
}
