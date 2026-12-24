use super::envelope::Envelope;
use super::length::LengthCounter;

const NOISE_PERIOD: [u16; 16] = [
    4, 8, 16, 32, 64, 96, 128, 160, 202, 254, 380, 508, 762, 1016, 2034, 4068,
];

pub(super) struct Noise {
    pub length: LengthCounter,

    mode: bool,
    timer: u16,
    period: u16,
    shift: u16,

    envelope: Envelope,
}

impl Default for Noise {
    fn default() -> Self {
        Noise {
            length: LengthCounter::default(),
            mode: false,
            timer: 0,
            period: NOISE_PERIOD[0],
            shift: 1,
            envelope: Envelope::default(),
        }
    }
}

impl Noise {
    pub(super) fn clock_envelope(&mut self) {
        self.envelope.clock();
    }

    pub(super) fn clock_length(&mut self) {
        self.length.clock();
    }

    pub(super) fn set_enabled(&mut self, enabled: bool) {
        self.length.set_enabled(enabled);
    }

    pub(super) fn write(&mut self, reg: u16, value: u8) {
        match reg {
            0 => {
                self.length.set_halt((value & (1 << 5)) != 0);
                self.envelope.write(value);
            }
            2 => {
                self.mode = value & (1 << 7) != 0;
                self.period = NOISE_PERIOD[(value & 0xF) as usize];
            }
            3 => {
                self.envelope.restart();
                self.length.load(value);
            }
            _ => {}
        }
    }

    pub(super) fn tick(&mut self) {
        if self.timer > 0 {
            self.timer -= 1;
        } else {
            self.timer = self.period - 1;
            let tap = if self.mode { 6 } else { 1 };
            let feedback = (self.shift ^ (self.shift >> tap)) & 1;
            self.shift = (self.shift >> 1) | (feedback << 14);
        }
    }

    pub(super) fn output(&self) -> u8 {
        if !self.length.active() || self.shift & 1 != 0 {
            return 0;
        }
        self.envelope.output()
    }
}
