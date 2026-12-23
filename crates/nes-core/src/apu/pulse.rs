const DUTY: [[u8; 8]; 4] = [
    [0, 1, 0, 0, 0, 0, 0, 0], // 12.5%
    [0, 1, 1, 0, 0, 0, 0, 0], // 25%
    [0, 1, 1, 1, 1, 0, 0, 0], // 50%
    [1, 0, 0, 1, 1, 1, 1, 1], // 25% inverted
];

#[derive(Default)]
pub(super) struct Pulse {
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
    pub(super) is_pulse2: bool,
}

impl Pulse {
    pub(super) fn tick(&mut self) {
        if self.timer == 0 {
            self.timer = self.period;
            self.step = (self.step + 1) % 8;
        } else {
            self.timer -= 1;
        }
    }

    pub(super) fn sweep_target(&self) -> u16 {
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

    pub(super) fn clock_sweep(&mut self) {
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

    pub(super) fn output(&self) -> u8 {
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

    pub(super) fn clock_length(&mut self) {
        if !self.halt && self.length > 0 {
            self.length -= 1;
        }
    }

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

    pub(super) fn write(&mut self, reg: u16, value: u8) {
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
                    self.length = super::LENGTH[(value >> 3) as usize];
                }
            }
            _ => {}
        }
    }
    pub(super) fn set_enabled(&mut self, enabled: bool) {
        self.enabled = enabled;
        if !enabled {
            self.length = 0;
        }
    }
}
