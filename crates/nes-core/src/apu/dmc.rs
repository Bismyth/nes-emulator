//NTSC PERIODS
const RATE_TABLE: [u16; 16] = [
    428, 380, 340, 320, 286, 254, 226, 214, 190, 160, 142, 128, 106, 84, 72, 54,
];

enum DmaRequest {
    Load(u8),
    Reload,
    Aborted,
}

pub(crate) struct Dmc {
    irq_enable: bool,
    sample_start: u16,
    sample_length: u16,

    loop_enabled: bool,
    sample_rate: u16,

    current_address: u16,
    bytes_remaining: u16,
    sample_buffer: Option<u8>,
    dma_request: Option<DmaRequest>,
    stopped_cycles: Option<u8>,

    output_level: u8,
    timer: u16,
    shift: u8,
    bits_remaining: u8,
    silence_flag: bool,

    timer_reloaded: bool,

    pub irq_flag: bool,
}

impl Default for Dmc {
    fn default() -> Self {
        Self {
            irq_enable: false,
            loop_enabled: false,
            sample_rate: RATE_TABLE[0],
            sample_start: 0xC000,
            sample_length: 1,
            current_address: 0,
            bytes_remaining: 0,
            sample_buffer: None,
            dma_request: None,
            stopped_cycles: None,
            timer: 0,
            shift: 0,
            output_level: 0,
            bits_remaining: 8,
            silence_flag: true,
            irq_flag: false,
            timer_reloaded: false,
        }
    }
}

impl Dmc {
    pub(super) fn tick(&mut self, get_cycle: bool) {
        if let Some(age) = &mut self.stopped_cycles {
            *age = age.saturating_add(1);
        }

        if let Some(DmaRequest::Load(delay)) = &mut self.dma_request {
            if *delay == 0 && get_cycle {
                self.dma_request = Some(DmaRequest::Reload);
            } else {
                *delay = delay.saturating_sub(1);
            }
        }
        self.timer_reloaded = false;

        if self.timer > 0 {
            self.timer -= 1;
            return;
        }

        self.timer = self.sample_rate - 1;
        self.timer_reloaded = true;

        if !self.silence_flag {
            let bit = (self.shift & 1) != 0;

            if bit && self.output_level < 126 {
                self.output_level += 2;
            }

            if !bit && self.output_level > 1 {
                self.output_level -= 2;
            }

            self.shift >>= 1;
        }

        self.bits_remaining -= 1;
        if self.bits_remaining == 0 {
            self.bits_remaining = 8;
            if let Some(c) = self.sample_buffer {
                self.shift = c;
                self.sample_buffer = None;
                if self.bytes_remaining > 0 {
                    if !matches!(self.dma_request, Some(DmaRequest::Load(_))) {
                        self.dma_request = Some(DmaRequest::Reload);
                    }
                } else if matches!(self.stopped_cycles, Some(1 | 2)) {
                    // A stop immediately before a reload leaves a one-cycle halt.
                    self.dma_request = Some(DmaRequest::Aborted);
                }

                self.silence_flag = false;
            } else {
                self.silence_flag = true;
            }
        }
    }

    pub(super) fn write(&mut self, addr: u16, value: u8) {
        match addr {
            0 => {
                self.irq_enable = value & (1 << 7) != 0;
                self.loop_enabled = value & (1 << 6) != 0;
                self.sample_rate = RATE_TABLE[(value & 0xF) as usize];
                if self.timer_reloaded {
                    self.timer = self.sample_rate - 1;
                }
                self.sample_rate = RATE_TABLE[(value & 0xF) as usize];

                if !self.irq_enable {
                    self.irq_flag = false;
                }
            }
            1 => {
                self.output_level = value & 0x7F;
            }
            2 => self.sample_start = 0xC000 + (value as u16) * 64,
            3 => self.sample_length = (value as u16) * 16 + 1,
            _ => {}
        }
    }

    pub(super) fn output(&self) -> u8 {
        self.output_level
    }

    pub(super) fn set_enabled(&mut self, enabled: bool) {
        if enabled && self.bytes_remaining == 0 {
            self.current_address = self.sample_start;
            self.bytes_remaining = self.sample_length;
            self.dma_request = Some(DmaRequest::Load(2));
        }
        if !enabled {
            if self.bytes_remaining > 0 {
                self.stopped_cycles = Some(0);
            }
            self.bytes_remaining = 0;
            if matches!(self.dma_request, Some(DmaRequest::Load(_))) {
                self.dma_request = None;
            }
        }
    }

    pub(super) fn active(&self) -> bool {
        self.bytes_remaining > 0
    }

    pub(super) fn pending_address(&self, get_cycle: bool) -> Option<u16> {
        let ready = match self.dma_request {
            Some(DmaRequest::Load(0)) => get_cycle,
            Some(DmaRequest::Reload) => true,
            Some(DmaRequest::Aborted) => false,
            _ => false,
        };
        if ready && self.sample_buffer.is_none() {
            Some(self.current_address)
        } else {
            None
        }
    }

    pub(super) fn aborted_dma(&self) -> bool {
        matches!(self.dma_request, Some(DmaRequest::Aborted))
    }

    pub(super) fn clear_aborted_dma(&mut self) {
        if self.aborted_dma() {
            self.dma_request = None;
        }
    }

    pub(super) fn receive_byte(&mut self, value: u8) {
        self.dma_request = None;
        self.sample_buffer = Some(value);
        if self.bytes_remaining == 0 {
            return;
        }
        self.current_address = self.current_address.wrapping_add(1) | 0x8000;
        self.bytes_remaining -= 1;
        if self.bytes_remaining == 0 {
            if self.loop_enabled {
                self.current_address = self.sample_start;
                self.bytes_remaining = self.sample_length;
            } else {
                self.stopped_cycles = Some(0);
                if self.irq_enable {
                    self.irq_flag = true;
                }
            }
        }
    }
}
