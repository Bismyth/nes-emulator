const LENGTH: [u8; 32] = [
    10, 254, 20, 2, 40, 4, 80, 6, 160, 8, 60, 10, 14, 12, 26, 14, 12, 16, 24, 18, 48, 20, 96, 22,
    192, 24, 72, 26, 16, 28, 32, 30,
];

#[derive(Default)]
pub(super) struct LengthCounter {
    enabled: bool,
    halt: bool,
    counter: u8,
}

impl LengthCounter {
    pub(super) fn set_enabled(&mut self, enabled: bool) {
        self.enabled = enabled;
        if !enabled {
            self.counter = 0;
        }
    }

    pub(super) fn set_halt(&mut self, halt: bool) {
        self.halt = halt;
    }

    pub(super) fn load(&mut self, value: u8) {
        if self.enabled {
            self.counter = LENGTH[(value >> 3) as usize];
        }
    }

    pub(super) fn clock(&mut self) {
        if !self.halt && self.counter > 0 {
            self.counter -= 1;
        }
    }

    pub(super) fn active(&self) -> bool {
        self.counter > 0
    }
}
