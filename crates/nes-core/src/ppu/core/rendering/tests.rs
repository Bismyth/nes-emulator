use super::{Bus, Ctrl, PpuCore, SPRITE_BEHIND_BG, SPRITE_PALETTE_MASK, SPRITE_ZERO, Status};
use crate::cartridge::Cartridge;

fn cartridge() -> Cartridge {
    let mut rom = vec![0; 16 + 0x4000];
    rom[..4].copy_from_slice(b"NES\x1a");
    rom[4] = 1;
    Cartridge::new(&rom).unwrap()
}

fn reference_sprites(core: &PpuCore, bus: &mut Bus, y: u16) -> [Option<(u8, bool, bool)>; 256] {
    let mut result = [None; 256];
    let tall = core.ctrl.contains(Ctrl::SPRITE_8X16);
    let height = if tall { 16 } else { 8 };
    for (i, sprite) in core.oam.0.as_chunks::<4>().0.iter().enumerate() {
        let mut row = y.wrapping_sub(sprite[0] as u16 + 1);
        if row >= height {
            continue;
        }
        let tile = sprite[1] as u16;
        let attr = sprite[2];
        if attr & 0x80 != 0 {
            row = height - 1 - row;
        }
        let addr = if tall {
            (tile & 1) * 0x1000 + (tile & 0xFE) * 16 + (row / 8) * 16 + row % 8
        } else {
            let table = if core.ctrl.contains(Ctrl::SPRITE_TABLE) {
                0x1000
            } else {
                0
            };
            table + tile * 16 + row
        };
        let (low, high) = (bus.read(addr), bus.read(addr + 8));
        for col in 0..8 {
            let Some(slot) = result.get_mut(sprite[3] as usize + col) else {
                break;
            };
            let bit = if attr & 0x40 != 0 { col } else { 7 - col };
            let pixel = ((high >> bit) & 1) << 1 | ((low >> bit) & 1);
            if pixel != 0 && slot.is_none() {
                *slot = Some((0x10 + (attr & 3) * 4 + pixel, attr & 0x20 != 0, i == 0));
            }
        }
    }
    result
}

fn random(seed: &mut u32) -> u8 {
    *seed = seed.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
    (*seed >> 24) as u8
}

#[test]
fn sprites_preserve_priority_transparency_and_right_edge() {
    let mut cartridge = cartridge();
    let mut vram = [0; 0x800];
    let mut bus = Bus::new(&mut vram, &mut cartridge);
    bus.write(0, 0b1010_0000);
    bus.write(8, 0b0110_0000);
    bus.write(16, 0xFF);

    let mut core = PpuCore::default();
    core.oam.0.fill(0xFF);
    core.oam.0[..12].copy_from_slice(&[
        0, 0, 0x20, 10, // Sprite zero is behind the background.
        0, 1, 0x43, 9, // Later sprites cannot cover an opaque earlier pixel.
        0, 0, 0x00, 254,
    ]);
    core.evaluate_sprites(&mut bus, 1);
    assert_eq!(&core.sprite_buf.0[9..14], &[0x1D, 0x71, 0x72, 0x73, 0x1D]);
    assert_eq!(&core.sprite_buf.0[254..257], &[0x11, 0x12, 0x13]);
}

#[test]
fn packed_sprite_evaluation_matches_original() {
    let mut cartridge = cartridge();
    let mut vram = [0; 0x800];
    let mut bus = Bus::new(&mut vram, &mut cartridge);
    let mut seed = 0x1234_5678;
    for addr in 0..0x2000 {
        bus.write(addr, random(&mut seed));
    }

    for case in 0..256 {
        let mut core = PpuCore::default();
        let y = [0, 1, 16, 120, 239, 255][case % 6];
        core.ctrl = Ctrl::from_bits_retain([0, 0x08, 0x20, 0x28][case % 4]);
        for sprite in core.oam.0.as_chunks_mut::<4>().0 {
            sprite[0] = if random(&mut seed) & 1 == 0 {
                (y as u8).wrapping_sub(random(&mut seed) % 18)
            } else {
                random(&mut seed)
            };
            sprite[1] = random(&mut seed);
            sprite[2] = random(&mut seed);
            sprite[3] = match random(&mut seed) & 3 {
                0 => 0,
                1 => 255 - random(&mut seed) % 8,
                _ => random(&mut seed),
            };
        }
        let expected = reference_sprites(&core, &mut bus, y);
        core.evaluate_sprites(&mut bus, y);
        for (x, expected) in expected.into_iter().enumerate() {
            let packed = expected.map_or(0, |(entry, behind, zero)| {
                entry
                    | if behind { SPRITE_BEHIND_BG } else { 0 }
                    | if zero { SPRITE_ZERO } else { 0 }
            });
            assert_eq!(core.sprite_buf.0[x], packed, "case {case}, x {x}");
        }
    }
}

#[test]
fn packed_sprite_composition_matches_original() {
    let mut cartridge = cartridge();
    let mut vram = [0; 0x800];
    let mut bus = Bus::new(&mut vram, &mut cartridge);
    let mut core = PpuCore::default();
    for (i, colour) in core.palette.iter_mut().enumerate() {
        *colour = i as u8 | 0xC0;
    }
    for mask in [0, 0x08, 0x10, 0x18, 0x1A, 0x1C, 0x1E] {
        for x in [0, 1, 7, 8, 127, 254, 255] {
            for entry in [0, 0x11, 0x1F] {
                for flags in [
                    0,
                    SPRITE_BEHIND_BG,
                    SPRITE_ZERO,
                    SPRITE_BEHIND_BG | SPRITE_ZERO,
                ] {
                    if entry == 0 && flags != 0 {
                        continue;
                    }
                    for background in [0, 3, 15] {
                        core.mask = mask;
                        core.status = Status::empty();
                        core.bg_pixels.fill(background);
                        core.sprite_buf.0[x] = entry | flags;
                        let colour = core.pixel_colour(&mut bus, x as u16);
                        let bg = if mask & 0x08 != 0 && (x >= 8 || mask & 0x02 != 0) {
                            core.bg_pixels[(x % 8) + core.fine_x as usize]
                        } else {
                            0
                        };
                        let sprite = if mask & 0x10 != 0 && (x >= 8 || mask & 0x04 != 0) {
                            entry | flags
                        } else {
                            0
                        };
                        let hit = sprite & SPRITE_ZERO != 0 && bg != 0 && x != 255;
                        let selected = if sprite != 0 && (flags & SPRITE_BEHIND_BG == 0 || bg == 0)
                        {
                            sprite & SPRITE_PALETTE_MASK
                        } else {
                            bg
                        };
                        assert_eq!(colour, core.palette[selected as usize] & 0x3F);
                        assert_eq!(core.status.contains(Status::SPRITE_ZERO_HIT), hit);
                    }
                }
            }
        }
    }
}
