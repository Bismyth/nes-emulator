mod address;
mod registers;
mod rendering;
mod timing;

use address::VramAddr;
use registers::{Ctrl, Status};
use rendering::Frame;

struct Oam([u8; 256]);

impl Default for Oam {
    fn default() -> Self {
        Self([0; 256])
    }
}

// Seven extra pixels let right-edge sprites be written without a clipping branch.
struct SpriteBuffer([u8; 263]);

impl Default for SpriteBuffer {
    fn default() -> Self {
        Self([0; 263])
    }
}

#[derive(Default)]
pub struct PpuCore {
    dot: u16,
    scanline: u16,
    ctrl: Ctrl,
    status: Status,
    pub nmi_pending: bool,

    palette: [u8; 32],

    pub(crate) v: VramAddr,
    pub(crate) t: VramAddr,

    fine_x: u8,

    write_toggle: bool,
    read_buffer: u8,
    open_bus: u8,

    clock: u64,
    open_bus_expiry: [u64; 8],

    frame_ready: bool,
    pub frame: Frame,

    oam: Oam,
    oam_addr: u8,
    mask: u8,
    sprite_buf: SpriteBuffer,

    bg_pixels: [u8; 16],
    bg_dirty: bool,

    suppress_vblank: bool,
    odd_frame: bool,
    skip_rendering: bool,
}
