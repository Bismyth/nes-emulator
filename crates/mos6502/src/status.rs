use super::CPU;

impl CPU {
    pub(crate) fn status(&self, brk: bool) -> u8 {
        (self.status.negative as u8) << 7
            | (self.status.overflow as u8) << 6
            | 1 << 5
            | (brk as u8) << 4
            | (self.status.decimal as u8) << 3
            | (self.status.interrupt_disable as u8) << 2
            | (self.status.zero as u8) << 1
            | self.status.carry as u8
    }

    pub(crate) fn set_status(&mut self, p: u8) {
        self.status.negative = p & 0x80 != 0;
        self.status.overflow = p & 0x40 != 0;
        self.status.decimal = p & 0x08 != 0;
        self.status.interrupt_disable = p & 0x04 != 0;
        self.status.zero = p & 0x02 != 0;
        self.status.carry = p & 0x01 != 0;
    }

    pub(crate) fn set_nz_flag(&mut self, value: u8) {
        self.status.zero = value == 0;
        self.status.negative = value & 0x80 != 0;
    }
}
