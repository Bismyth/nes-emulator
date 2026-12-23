#[derive(Default)]
pub struct Controller {
    buttons: u8, // bit 0 = A, 1 = B, ... 7 = Right
    shift: u8,
    strobe: bool,
}

impl Controller {
    pub fn set_buttons(&mut self, buttons: u8) {
        self.buttons = buttons;
    }

    pub fn write(&mut self, value: u8) {
        let strobe = value & 1 != 0;
        if self.strobe || strobe {
            self.shift = self.buttons;
        }
        self.strobe = strobe;
    }

    pub fn read(&mut self) -> u8 {
        if self.strobe {
            return self.buttons & 1;
        }
        let bit = self.shift & 1;
        self.shift = (self.shift >> 1) | 0x80;
        bit
    }
}
