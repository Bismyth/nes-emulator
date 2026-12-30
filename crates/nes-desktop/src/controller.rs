use minifb::{Key, Window};

const KEYMAP: [Key; 8] = [
    Key::Z,          // A
    Key::X,          // B
    Key::RightShift, // SELECT
    Key::Enter,      // START
    Key::Up,         // UP
    Key::Down,       // DOWN
    Key::Left,       // LEFT
    Key::Right,      // RIGHT
];

pub fn poll_keys(window: &Window) -> u8 {
    let mut result = 0u8;
    for (i, &key) in KEYMAP.iter().enumerate() {
        if window.is_key_down(key) {
            result |= 1 << (i as u8)
        }
    }
    result
}

pub const PANEL_HEIGHT: usize = 48;

const OFF: u32 = 0x555555;
const ON: u32 = 0x9E3AD0;

fn rect(buf: &mut [u32], stride: usize, x: usize, y: usize, w: usize, h: usize, colour: u32) {
    for row in y..y + h {
        let start = row * stride + x;
        buf[start..start + w].fill(colour);
    }
}

const TEXT: u32 = 0xffffff;

// 5x7 bitmaps, one row per byte, bit 4 = leftmost pixel
const LETTER_A: [u8; 7] = [0x0E, 0x11, 0x11, 0x1F, 0x11, 0x11, 0x11];
const LETTER_B: [u8; 7] = [0x1E, 0x11, 0x11, 0x1E, 0x11, 0x11, 0x1E];

fn circle(buf: &mut [u32], stride: usize, cx: usize, cy: usize, r: usize, colour: u32) {
    for y in cy - r..=cy + r {
        for x in cx - r..=cx + r {
            let dx = x.abs_diff(cx);
            let dy = y.abs_diff(cy);
            if dx * dx + dy * dy <= r * r + r {
                buf[y * stride + x] = colour;
            }
        }
    }
}

fn letter(buf: &mut [u32], stride: usize, x: usize, y: usize, rows: &[u8; 7]) {
    for (dy, bits) in rows.iter().enumerate() {
        for dx in 0..5 {
            if bits & (0x10 >> dx) != 0 {
                rect(buf, stride, x + dx * 2, y + dy * 2, 2, 2, TEXT);
            }
        }
    }
}

pub fn draw(buf: &mut [u32], stride: usize, top: usize, keys: u8) {
    // (bit, x, y, width, height)
    const BUTTONS: [(u8, usize, usize, usize, usize); 6] = [
        (2, 100, 22, 20, 7), // Select
        (3, 136, 22, 20, 7), // Start
        (4, 27, 9, 10, 10),  // Up
        (5, 27, 29, 10, 10), // Down
        (6, 17, 19, 10, 10), // Left
        (7, 37, 19, 10, 10), // Right
    ];

    rect(buf, stride, 27, top + 19, 10, 10, OFF); // D-pad centre

    for (bit, x, y, w, h) in BUTTONS {
        let colour = if keys & (1 << bit) != 0 { ON } else { OFF };
        rect(buf, stride, x, top + y, w, h, colour);
    }
    for (bit, cx, cy, glyph) in [(1, 196, 24, &LETTER_B), (0, 232, 24, &LETTER_A)] {
        let colour = if keys & (1 << bit) != 0 { ON } else { OFF };
        circle(buf, stride, cx, top + cy, 10, colour);
        letter(buf, stride, cx - 5, top + cy - 7, glyph);
    }
}
