const T_SEQUENCE: [u8; 32] = [
    15, 14, 13, 12, 11, 10, 9, 8, 7, 6, 5, 4, 3, 2, 1, 0, 0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12,
    13, 14, 15,
];

#[derive(Default)]
pub(super) struct Triangle {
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
    pub(super) fn tick(&mut self) {
        if self.timer == 0 {
            self.timer = self.period;
            if self.length > 0 && self.linear > 0 {
                self.step = (self.step + 1) % 32;
            }
        } else {
            self.timer -= 1;
        }
    }

    pub(super) fn write(&mut self, reg: u16, value: u8) {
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
                    self.length = super::LENGTH[(value >> 3) as usize];
                }
            }
            _ => {}
        }
    }

    pub(super) fn clock_linear(&mut self) {
        if self.linear_reload {
            self.linear = self.linear_reload_value;
        } else if self.linear > 0 {
            self.linear -= 1;
        }

        if !self.halt {
            self.linear_reload = false;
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

    pub(super) fn output(&self) -> u8 {
        T_SEQUENCE[self.step as usize]
    }
}
