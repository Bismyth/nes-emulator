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

struct Triange {
    enabled: bool,
    period: u8,
    timer: u8,
    step: u8,
    length: u8,
    halt: bool,
}

#[derive(Default)]
pub struct Apu {
    pub sample_rate: u32,
    acc: u32,
    pub samples: Vec<f32>,
    odd_cycle: bool,
    pulses: [Pulse; 2],
    frame_counter: u32,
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

        self.acc += self.sample_rate;
        if self.acc >= CPU_HZ {
            self.acc -= CPU_HZ;
            let pulse = self.pulses[0].output() + self.pulses[1].output();
            self.samples.push(0.00752 * pulse as f32);
        }
    }

    fn quarter_frame(&mut self) {
        for p in &mut self.pulses {
            p.clock_envelope();
        }
    }

    fn half_frame(&mut self) {
        for p in &mut self.pulses {
            p.clock_length();
            p.clock_sweep();
        }
    }

    pub fn write(&mut self, addr: u16, value: u8) {
        match addr {
            0x4000..=0x4007 => {
                let channel = ((addr >> 2) & 1) as usize;
                self.pulses[channel].write(addr & 3, value);
            }

            0x4015 => {
                for (i, p) in self.pulses.iter_mut().enumerate() {
                    p.set_enabled(value & (1 << i) != 0);
                }
            }
            _ => {}
        }
    }
}
