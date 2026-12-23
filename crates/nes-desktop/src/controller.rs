use minifb::{Key, Window};

const KEYMAP: [Key; 8] = [
    Key::Z,          // A
    Key::A,          // B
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
