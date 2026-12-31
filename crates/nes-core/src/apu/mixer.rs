const CPU_HZ: u32 = 1_789_773; // NTSC

use super::dmc::Dmc;
use super::noise::Noise;
use super::pulse::Pulse;
use super::triangle::Triangle;

pub struct Apu {
    pub sample_rate: u32,
    acc: u32,
    should_output: bool,
    pub samples: Vec<f32>,
    odd_cycle: bool,
    pulses: [Pulse; 2],
    triangle: Triangle,
    noise: Noise,
    dmc: Dmc,
    frame_counter: u32,
    pulse_sum: u32,
    tri_sum: u32,
    noise_sum: u32,
    dmc_sum: u32,
    mix_ticks: u32,
    previous_input: f32,
    previous_output: f32,
    five_step: bool,
    irq_inhibit: bool,
    frame_irq: bool,
    frame_irq_clear_pending: bool,
    frame_reset_delay: u8,
}

impl Default for Apu {
    fn default() -> Self {
        let mut p2 = Pulse::default();
        p2.is_pulse2 = true;

        Self {
            sample_rate: 0,
            acc: 0,
            should_output: true,
            samples: vec![],
            odd_cycle: false,
            pulses: [Pulse::default(), p2],
            triangle: Triangle::default(),
            noise: Noise::default(),
            dmc: Dmc::default(),
            frame_counter: 0,
            pulse_sum: 0,
            tri_sum: 0,
            noise_sum: 0,
            dmc_sum: 0,
            mix_ticks: 0,
            previous_input: 0.0,
            previous_output: 0.0,
            five_step: false,
            irq_inhibit: false,
            frame_irq: false,
            frame_irq_clear_pending: false,
            frame_reset_delay: 0,
        }
    }
}

impl Apu {
    pub fn tick(&mut self) {
        // A $4015 read clears the frame IRQ at the next get cycle.
        if self.get_cycle() && self.frame_irq_clear_pending {
            self.frame_irq = false;
            self.frame_irq_clear_pending = false;
        }

        self.triangle.tick();
        self.noise.tick();
        self.dmc.tick(self.get_cycle());
        if self.odd_cycle {
            for p in &mut self.pulses {
                p.tick();
            }
        }

        self.odd_cycle = !self.odd_cycle;
        self.frame_counter += 1;

        if self.frame_reset_delay > 0 {
            self.frame_reset_delay -= 1;
            if self.frame_reset_delay == 0 {
                self.frame_counter = 0;
                if self.five_step {
                    self.quarter_frame();
                    self.half_frame();
                }
            }
        }

        match (self.frame_counter, self.five_step) {
            (7457 | 22371, _) => self.quarter_frame(),
            (14913, _) | (37281, true) => {
                self.quarter_frame();
                self.half_frame();
            }
            (29829, false) => {
                self.quarter_frame();
                self.half_frame();
                self.frame_irq = true;
            }
            (29828, false) => self.frame_irq = true,
            (29830, false) => {
                self.frame_irq = !self.irq_inhibit;
                self.frame_counter = 0;
            }
            (37282, true) => self.frame_counter = 0,
            _ => {}
        }
        if !self.should_output {
            return;
        }

        if self.odd_cycle {
            let pulse = self.pulses[0].output() + self.pulses[1].output();
            self.pulse_sum += pulse as u32;
            self.tri_sum += self.triangle.output() as u32;
            self.noise_sum += self.noise.output() as u32;
            self.dmc_sum += self.dmc.output() as u32;
            self.mix_ticks += 1;
        }

        self.acc += self.sample_rate;
        if self.acc >= CPU_HZ {
            self.acc -= CPU_HZ;
            let input = (0.00752 * self.pulse_sum as f32
                + 0.00851 * self.tri_sum as f32
                + 0.00494 * self.noise_sum as f32
                + 0.00335 * self.dmc_sum as f32)
                / self.mix_ticks as f32;
            self.pulse_sum = 0;
            self.tri_sum = 0;
            self.noise_sum = 0;
            self.dmc_sum = 0;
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
            0x4010..=0x4013 => {
                self.dmc.write(addr & 3, value);
            }
            0x4015 => {
                for (i, p) in self.pulses.iter_mut().enumerate() {
                    p.set_enabled(value & (1 << i) != 0);
                }
                self.dmc.irq_flag = false;
                self.dmc.set_enabled(value & 0x10 != 0);
                self.triangle.set_enabled(value & 0x04 != 0);
                self.noise.set_enabled(value & 0x08 != 0);
            }
            0x4017 => {
                self.five_step = value & 0x80 != 0;
                self.irq_inhibit = value & 0x40 != 0;
                if self.irq_inhibit {
                    self.frame_irq = false;
                }
                self.frame_reset_delay = if self.get_cycle() { 3 } else { 4 };
            }
            _ => {}
        }
    }
    pub fn irq(&self) -> bool {
        (self.frame_irq && !self.irq_inhibit) || self.dmc.irq_flag
    }
    pub fn read_status(&mut self) -> u8 {
        let mut status = (self.frame_irq as u8) << 6;
        self.frame_irq_clear_pending = true;

        status |= (self.dmc.irq_flag as u8) << 7;

        status |= (self.dmc.active() as u8) << 4;
        status |= (self.noise.length.active() as u8) << 3;
        status |= (self.triangle.length.active() as u8) << 2;
        status |= (self.pulses[1].length.active() as u8) << 1;
        status |= self.pulses[0].length.active() as u8;

        status
    }
    pub fn set_output(&mut self, enabled: bool) {
        self.should_output = enabled;
    }

    pub fn get_address(&self) -> Option<u16> {
        self.dmc.pending_address(self.get_cycle())
    }

    pub(crate) fn aborted_dma(&self) -> bool {
        self.dmc.aborted_dma()
    }

    pub(crate) fn clear_aborted_dma(&mut self) {
        self.dmc.clear_aborted_dma();
    }

    pub(crate) fn get_cycle(&self) -> bool {
        !self.odd_cycle
    }

    pub fn receive_byte(&mut self, data: u8) {
        self.dmc.receive_byte(data);
    }
}
