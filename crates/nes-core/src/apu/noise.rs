const NOISE_PERIOD: [u16; 16] = [
    4, 8, 16, 32, 64, 96, 128, 160, 202, 254, 380, 508, 762, 1016, 2034, 4068,
];

pub(super) struct Noise {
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
    pub(super) fn clock_envelope(&mut self) {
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

    pub(super) fn clock_length(&mut self) {
        if !self.halt && self.length > 0 {
            self.length -= 1;
        }
    }

    pub(super) fn set_enabled(&mut self, enabled: bool) {
        self.enabled = enabled;
        if !enabled {
            self.length = 0;
        }
    }

    pub(super) fn write(&mut self, reg: u16, value: u8) {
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
                    self.length = super::LENGTH[(value >> 3) as usize];
                }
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

    pub(super) fn output(&mut self) -> u8 {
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
