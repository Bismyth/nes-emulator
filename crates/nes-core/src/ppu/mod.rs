use crate::cartridge::Cartridge;
use crate::{FRAME_HEIGHT, FRAME_WIDTH};
use bitflags::bitflags;

pub struct Ppu {
    core: PpuCore,
    vram: [u8; 0x800],
}

impl Default for Ppu {
    fn default() -> Self {
        Self {
            core: PpuCore::default(),
            vram: [0; 0x800],
        }
    }
}

struct Bus<'a> {
    vram: &'a mut [u8; 0x800],
    cartridge: &'a mut Cartridge,
}

impl<'a> Bus<'a> {
    fn new(vram: &'a mut [u8; 0x800], cartridge: &'a mut Cartridge) -> Self {
        Self { vram, cartridge }
    }

    fn read(&mut self, addr: u16) -> u8 {
        self.cartridge.ppu_read(addr, self.vram).unwrap_or_default()
    }

    fn write(&mut self, addr: u16, value: u8) {
        self.cartridge.ppu_write(addr, value, self.vram);
    }
}

impl Ppu {
    pub fn tick(&mut self, cartridge: &mut Cartridge) {
        let mut bus = Bus::new(&mut self.vram, cartridge);
        self.core.tick(&mut bus);
    }

    pub fn read(&mut self, cartridge: &mut Cartridge, addr: u16) -> u8 {
        let mut bus = Bus::new(&mut self.vram, cartridge);
        self.core.read(&mut bus, addr)
    }

    pub fn write(&mut self, cartridge: &mut Cartridge, addr: u16, value: u8) {
        let mut bus = Bus::new(&mut self.vram, cartridge);
        self.core.write(&mut bus, addr, value);
    }

    pub fn take_nmi(&mut self) -> bool {
        self.core.take_nmi()
    }

    pub fn frame(&self) -> &[u8] {
        &self.core.frame.0
    }

    pub fn take_frame_ready(&mut self) -> bool {
        self.core.take_frame_ready()
    }
}

bitflags! {
    #[derive(Clone, Copy, Default)]
    pub struct Ctrl: u8 {
        const NAMETABLE_X     = 1 << 0;
        const NAMETABLE_Y     = 1 << 1;
        const INCREMENT_32    = 1 << 2;
        const SPRITE_TABLE    = 1 << 3;
        const BG_TABLE        = 1 << 4;
        const SPRITE_8X16     = 1 << 5;
        const MASTER_SLAVE    = 1 << 6;
        const NMI_ENABLE      = 1 << 7;
    }
    #[derive(Clone, Copy, Default)]
     pub struct Status: u8 {
        const SPRITE_OVERFLOW = 1 << 5;
        const SPRITE_ZERO_HIT = 1 << 6;
        const VBLANK          = 1 << 7;
    }
}

struct Oam([u8; 256]);

impl Default for Oam {
    fn default() -> Self {
        Self([0; 256])
    }
}

#[derive(Clone, Copy, Default)]
struct SpriteLine {
    x: u8,
    attr: u8,
    low: u8,
    high: u8,
    is_zero: bool,
}

#[derive(Clone, Copy, Default)]
struct VramAddr(u16);

impl VramAddr {
    const COARSE_X: u16 = 0x1F;
    const COARSE_Y: u16 = 0x3E0;
    const NAMETABLE_X: u16 = 0x400;
    const NAMETABLE_Y: u16 = 0x800;
    const FINE_Y: u16 = 0x7000;

    fn get(self, mask: u16) -> u16 {
        (self.0 & mask) >> mask.trailing_zeros()
    }

    fn set(&mut self, mask: u16, value: u16) {
        self.0 = (self.0 & !mask) | ((value << mask.trailing_zeros()) & mask);
    }

    fn copy_from(&mut self, other: Self, mask: u16) {
        self.0 = (self.0 & !mask) | (other.0 & mask);
    }

    fn incr_x(&mut self) {
        if self.get(VramAddr::COARSE_X) == 31 {
            self.set(VramAddr::COARSE_X, 0);
            self.0 ^= VramAddr::NAMETABLE_X;
        } else {
            self.0 += 1;
        }
    }

    fn incr_y(&mut self) {
        let fine_y = self.get(VramAddr::FINE_Y) + 1;

        self.set(VramAddr::FINE_Y, fine_y & 0x7);
        if fine_y & 8 != 0 {
            match self.get(VramAddr::COARSE_Y) {
                29 => {
                    self.set(VramAddr::COARSE_Y, 0);
                    self.0 ^= VramAddr::NAMETABLE_Y;
                }
                31 => self.set(VramAddr::COARSE_Y, 0),
                y => self.set(VramAddr::COARSE_Y, y + 1),
            }
        }
    }
}

#[derive(Default)]
pub struct PpuCore {
    dot: u16,
    scanline: u16,
    ctrl: Ctrl,
    status: Status,
    nmi_pending: bool,

    palette: [u8; 32],

    v: VramAddr,
    t: VramAddr,

    fine_x: u8,

    write_toggle: bool,
    read_buffer: u8,
    open_bus: u8,

    frame_ready: bool,
    frame: Frame,

    oam: Oam,
    oam_addr: u8,
    mask: u8,
    sprite_line: Vec<SpriteLine>,
}

pub struct Frame(pub [u8; (FRAME_WIDTH * FRAME_HEIGHT) as usize]);

impl Default for Frame {
    fn default() -> Self {
        Self([0; (FRAME_WIDTH * FRAME_HEIGHT) as usize])
    }
}

fn palette_index(addr: u16) -> usize {
    let i = (addr & 0x1F) as usize;
    if i >= 0x10 && i.is_multiple_of(4) {
        i - 0x10
    } else {
        i
    }
}

impl PpuCore {
    fn take_nmi(&mut self) -> bool {
        let result = self.nmi_pending;
        self.nmi_pending = false;
        result
    }

    fn take_frame_ready(&mut self) -> bool {
        let result = self.frame_ready;
        self.frame_ready = false;
        result
    }

    fn increment_address(&mut self) {
        let step = if self.ctrl.contains(Ctrl::INCREMENT_32) {
            32
        } else {
            1
        };

        self.v.0 = (self.v.0 + step) & 0x7FFF;
    }

    fn read(&mut self, bus: &mut Bus, addr: u16) -> u8 {
        let result = match addr {
            2 => {
                let result = (self.status.bits() & 0xE0) | (self.open_bus & 0x1F);
                self.status.remove(Status::VBLANK);
                self.write_toggle = false;
                result
            }
            4 => self.oam.0[self.oam_addr as usize],
            7 => {
                let addr = self.v.0 & 0x3FFF;
                let fetched = bus.read(addr);
                let result = if addr >= 0x3F00 {
                    let palette = self.palette[palette_index(addr)];
                    (self.open_bus & 0xC0) | palette
                } else {
                    self.read_buffer
                };
                self.read_buffer = fetched;
                self.increment_address();
                result
            }
            _ => self.open_bus,
        };
        self.open_bus = result;
        result
    }

    fn write(&mut self, bus: &mut Bus, addr: u16, value: u8) {
        self.open_bus = value;
        match addr {
            0 => {
                let was_enabled = self.ctrl.contains(Ctrl::NMI_ENABLE);
                self.ctrl = Ctrl::from_bits_retain(value);
                if !was_enabled
                    && self.ctrl.contains(Ctrl::NMI_ENABLE)
                    && self.status.contains(Status::VBLANK)
                {
                    self.nmi_pending = true;
                }
                self.t.set(
                    VramAddr::NAMETABLE_X | VramAddr::NAMETABLE_Y,
                    (value & 3) as u16,
                );
            }
            1 => self.mask = value,
            3 => self.oam_addr = value,
            4 => {
                self.oam.0[self.oam_addr as usize] = value;
                self.oam_addr = self.oam_addr.wrapping_add(1);
            }
            5 => {
                if self.write_toggle {
                    self.t.set(VramAddr::COARSE_Y, (value >> 3) as u16);
                    self.t.set(VramAddr::FINE_Y, (value & 7) as u16);
                } else {
                    self.t.set(VramAddr::COARSE_X, (value >> 3) as u16);
                    self.fine_x = value & 7
                }
                self.write_toggle = !self.write_toggle;
            }
            6 => {
                if self.write_toggle {
                    self.t.set(0xFF, value as u16);
                    self.v.0 = self.t.0;
                } else {
                    self.t.set(0x7F00, (value & 0x3F) as u16);
                }
                self.write_toggle = !self.write_toggle;
            }
            7 => {
                let addr = self.v.0 & 0x3FFF;
                if addr >= 0x3F00 {
                    self.palette[palette_index(addr)] = value & 0x3F;
                } else {
                    bus.write(addr, value);
                }

                self.increment_address();
            }
            _ => {}
        }
    }

    fn tick(&mut self, bus: &mut Bus) {
        match (self.scanline, self.dot) {
            (0..=239, 0) => self.evaluate_sprites(bus, self.scanline),
            (0..=239, 1..=256) => {
                let x = self.dot - 1;
                let index = (self.scanline * FRAME_WIDTH + x) as usize;
                self.frame.0[index] = self.pixel_colour(bus, x);
                bus.cartridge.clock_scanline();
            }
            (241, 1) => {
                self.status.set(Status::VBLANK, true);
                self.frame_ready = true;
                if self.ctrl.contains(Ctrl::NMI_ENABLE) {
                    self.nmi_pending = true;
                }
            }
            (261, 1) => self.status = Status::empty(),
            _ => {}
        }

        let rendering = self.mask & 0x18 != 0;
        let render_line = matches!(self.scanline, 0..=239 | 261);
        if rendering && render_line {
            if self.dot >= 8 && self.dot <= FRAME_WIDTH && self.dot.is_multiple_of(8) {
                self.v.incr_x();
            }
            if self.dot == FRAME_WIDTH {
                self.v.incr_y();
            }
            if self.dot == 257 {
                self.v
                    .copy_from(self.t, VramAddr::COARSE_X | VramAddr::NAMETABLE_X);
            }
            if self.scanline == 261 && self.dot >= 280 && self.dot <= 304 {
                self.v.copy_from(
                    self.t,
                    VramAddr::FINE_Y | VramAddr::COARSE_Y | VramAddr::NAMETABLE_Y,
                );
            }
        }

        self.incr_dot();
    }

    fn pixel_colour(&mut self, bus: &mut Bus, x: u16) -> u8 {
        let show_bg = self.mask & 0x08 != 0 && (x >= 8 || self.mask & 0x02 != 0);
        let show_sprites = self.mask & 0x10 != 0 && (x >= 8 || self.mask & 0x04 != 0);

        let bg = if show_bg {
            self.background_entry(bus, x)
        } else {
            0
        };
        let sprite = if show_sprites {
            self.sprite_pixel(x)
        } else {
            None
        };

        if let Some((_, _, true)) = sprite
            && bg != 0
            && x != 255
        {
            self.status.insert(Status::SPRITE_ZERO_HIT);
        }

        let entry = match sprite {
            Some((e, behind, _)) if !behind || bg == 0 => e,
            _ => bg,
        };
        self.palette[entry as usize] & 0x3F
    }

    fn background_entry(&mut self, bus: &mut Bus, x: u16) -> u8 {
        let column = x % 8 + self.fine_x as u16;
        let mut addr = self.v;
        if column >= 8 {
            addr.incr_x();
        }
        let tile = bus.read(0x2000 | (addr.0 & 0x0FFF)) as u16;

        let patterns: u16 = if self.ctrl.contains(Ctrl::BG_TABLE) {
            0x1000
        } else {
            0
        };
        let row = patterns + tile * 16 + addr.get(VramAddr::FINE_Y);
        let lo = bus.read(row);
        let hi = bus.read(row + 8);

        let bit = 7 - column % 8;
        let pixel = ((hi >> bit) & 1) << 1 | ((lo >> bit) & 1);

        let coarse_x = addr.get(VramAddr::COARSE_X);
        let coarse_y = addr.get(VramAddr::COARSE_Y);
        let attr_addr = 0x23C0 | (addr.0 & 0x0C00) | (coarse_y / 4) << 3 | (coarse_x / 4);
        let attr = bus.read(attr_addr);
        let shift = (coarse_y & 2) * 2 + (coarse_x & 2);
        let group = (attr >> shift) & 0x03;

        if pixel == 0 { 0 } else { group * 4 + pixel }
    }

    fn evaluate_sprites(&mut self, bus: &mut Bus, y: u16) {
        let tall = self.ctrl.contains(Ctrl::SPRITE_8X16);
        let height = if tall { 16 } else { 8 };

        self.sprite_line.clear();
        for (i, s) in self.oam.0.as_chunks::<4>().0.iter().enumerate() {
            let mut row = y.wrapping_sub(s[0] as u16 + 1);
            if row >= height {
                continue;
            }

            let (tile, attr) = (s[1] as u16, s[2]);
            if attr & 0x80 != 0 {
                row = height - 1 - row;
            }

            let addr = if tall {
                (tile & 1) * 0x1000 + (tile & 0xFE) * 16 + (row / 8) * 16 + row % 8
            } else {
                let table = if self.ctrl.contains(Ctrl::SPRITE_TABLE) {
                    0x1000
                } else {
                    0
                };
                table + tile * 16 + row
            };

            self.sprite_line.push(SpriteLine {
                x: s[3],
                attr,
                low: bus.read(addr),
                high: bus.read(addr + 8),
                is_zero: i == 0,
            });
        }
    }

    fn sprite_pixel(&self, x: u16) -> Option<(u8, bool, bool)> {
        for sprite in &self.sprite_line {
            let col = x.wrapping_sub(sprite.x as u16);
            if col >= 8 {
                continue;
            }

            let col = if sprite.attr & 0x40 != 0 {
                7 - col
            } else {
                col
            };
            let bit = 7 - col;
            let pixel = ((sprite.high >> bit) & 1) << 1 | ((sprite.low >> bit) & 1);
            if pixel != 0 {
                return Some((
                    0x10 + (sprite.attr & 3) * 4 + pixel,
                    sprite.attr & 0x20 != 0,
                    sprite.is_zero,
                ));
            }
        }
        None
    }

    fn incr_dot(&mut self) {
        self.dot += 1;
        if self.dot >= 341 {
            self.dot %= 341;
            self.scanline += 1;
            if self.scanline > 261 {
                self.scanline = 0;
            }
        }
    }
}
