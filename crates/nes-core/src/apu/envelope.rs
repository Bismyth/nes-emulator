#[derive(Default)]
pub(super) struct Envelope {
    start: bool,
    constant_volume: bool,
    decay: u8,
    divider: u8,
    volume: u8,
    loop_flag: bool,
}

impl Envelope {
    pub(super) fn write(&mut self, value: u8) {
        self.volume = value & 0x0F;
        self.constant_volume = value & 0x10 != 0;
        self.loop_flag = value & 0x20 != 0;
    }

    pub(super) fn restart(&mut self) {
        self.start = true;
    }

    pub(super) fn clock(&mut self) {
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
            } else if self.loop_flag {
                self.decay = 15;
            }
        }
    }

    pub(super) fn output(&self) -> u8 {
        if self.constant_volume {
            self.volume
        } else {
            self.decay
        }
    }
}
