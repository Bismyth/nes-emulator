# nes-libretro

Build the libretro core with `cargo build --release -p nes-libretro`. Load
`target/release/libnes_libretro.so` in a libretro frontend (the filename
extension differs on macOS and Windows), then load an iNES `.nes` ROM.

The adapter uses NTSC timing, 48 kHz stereo audio, and the first libretro
joypad. The emulator currently supports mapper 0 only; trainers, four-screen
mirroring, and NES 2.0 files are not supported. Save states, battery-backed
RAM, and a second controller are not implemented.
