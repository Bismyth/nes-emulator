const CPU_HZ: u32 = 1_789_773; // NTSC

use super::noise::Noise;
use super::pulse::Pulse;
use super::triangle::Triangle;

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
    five_step: bool,
    irq_inhibit: bool,
    frame_irq: bool,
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

        match (self.frame_counter, self.five_step) {
            (7457 | 22371, _) => self.quarter_frame(),
            (14913, _) | (37281, true) => {
                self.quarter_frame();
                self.half_frame();
            }
            (29829, false) => {
                self.quarter_frame();
                self.half_frame();
                self.frame_irq |= !self.irq_inhibit;
            }
            (29830, false) | (37282, true) => self.frame_counter = 0,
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
            0x4017 => {
                self.five_step = value & 0x80 != 0;
                self.irq_inhibit = value & 0x40 != 0;
                if self.irq_inhibit {
                    self.frame_irq = false;
                }
                self.frame_counter = 0;
                if self.five_step {
                    self.quarter_frame();
                    self.half_frame();
                }
            }
            _ => {}
        }
    }
    pub fn irq(&self) -> bool {
        self.frame_irq
    }
    pub fn read_status(&mut self) -> u8 {
        let status = (self.frame_irq as u8) << 6;

        self.frame_irq = false;
        status
    }
}
