// use libretro::{RETRO_DEVICE_ID_JOYPAD_A, RETRO_ENVIRONMENT_SET_PIXEL_FORMAT, RawGameInfo};
// use nes_libretro::*;
// use std::{
//     ffi::c_void,
//     ptr,
//     sync::{
//         Mutex,
//         atomic::{AtomicBool, Ordering},
//     },
// };

// fn test_rom() -> Vec<u8> {
//     let mut rom = vec![0; 16 + 16_384];
//     rom[..4].copy_from_slice(b"NES\x1a");
//     rom[4] = 1;
//     rom[16..19].copy_from_slice(&[0x4c, 0x00, 0x80]); // JMP $8000
//     rom[16 + 0x3ffc..16 + 0x3ffe].copy_from_slice(&[0x00, 0x80]);
//     rom
// }

// #[test]
// fn validates_mapper_zero_roms() {
//     let valid = test_rom();
//     assert_eq!(validate_rom(&valid), Ok(()));
//     assert!(validate_rom(&valid[..15]).is_err());
//     assert!(validate_rom(&valid[..valid.len() - 1]).is_err());
//     for (index, value) in [
//         (0, 0),
//         (4, 0),
//         (4, 3),
//         (5, 2),
//         (6, 4),
//         (6, 8),
//         (6, 16),
//         (7, 8),
//         (7, 16),
//     ] {
//         let mut rom = valid.clone();
//         rom[index] = value;
//         assert!(validate_rom(&rom).is_err(), "header[{index}] = {value}");
//     }
//     let mut chr = valid;
//     chr[5] = 1;
//     chr.resize(chr.len() + 8192, 0);
//     assert!(validate_rom(&chr).is_ok());
// }

// #[test]
// fn maps_each_joypad_button_to_the_nes_bit_order() {
//     for (bit, expected) in BUTTONS.iter().copied().enumerate() {
//         assert_eq!(controller_buttons(|button| button == expected), 1 << bit);
//     }
//     assert_eq!(controller_buttons(|_| true), 0xff);
//     assert_eq!(controller_buttons(|_| false), 0);
// }

// #[derive(Default)]
// struct Captured {
//     polls: usize,
//     queries: Vec<(u32, u32, u32, u32)>,
//     frames: Vec<(u32, u32, usize, u32)>,
//     audio: Vec<usize>,
//     stereo: bool,
//     format: Option<PixelFormat>,
// }

// static CAPTURED: Mutex<Captured> = Mutex::new(Captured {
//     polls: 0,
//     queries: Vec::new(),
//     frames: Vec::new(),
//     audio: Vec::new(),
//     stereo: true,
//     format: None,
// });
// static ACCEPT_FORMAT: AtomicBool = AtomicBool::new(true);

// unsafe extern "C" fn environment(command: u32, data: *mut c_void) -> bool {
//     if command == RETRO_ENVIRONMENT_SET_PIXEL_FORMAT {
//         CAPTURED.lock().unwrap().format = Some(unsafe { *data.cast::<PixelFormat>() });
//         ACCEPT_FORMAT.load(Ordering::Relaxed)
//     } else {
//         false
//     }
// }

// unsafe extern "C" fn poll() {
//     CAPTURED.lock().unwrap().polls += 1;
// }

// unsafe extern "C" fn input(port: u32, device: u32, index: u32, id: u32) -> i16 {
//     CAPTURED
//         .lock()
//         .unwrap()
//         .queries
//         .push((port, device, index, id));
//     i16::from(id == RETRO_DEVICE_ID_JOYPAD_A)
// }

// unsafe extern "C" fn video(data: *const c_void, width: u32, height: u32, pitch: usize) {
//     let first = unsafe { *data.cast::<u32>() };
//     CAPTURED
//         .lock()
//         .unwrap()
//         .frames
//         .push((width, height, pitch, first));
// }

// unsafe extern "C" fn audio(data: *const i16, frames: usize) -> usize {
//     let samples = unsafe { std::slice::from_raw_parts(data, frames * 2) };
//     let mut captured = CAPTURED.lock().unwrap();
//     captured.audio.push(frames);
//     captured.stereo &= samples
//         .as_chunks::<2>()
//         .0
//         .iter()
//         .all(|pair| pair[0] == pair[1]);
//     frames
// }

// #[test]
// fn frontend_lifecycle_runs_video_audio_and_input() {
//     retro_set_environment(Some(environment));
//     retro_set_video_refresh(Some(video));
//     retro_set_audio_sample_batch(Some(audio));
//     retro_set_input_poll(Some(poll));
//     retro_set_input_state(Some(input));
//     retro_init();

//     assert!(!retro_load_game(ptr::null()));
//     let rom = test_rom();
//     let game = RawGameInfo {
//         data: rom.as_ptr().cast(),
//         size: rom.len(),
//         ..Default::default()
//     };
//     ACCEPT_FORMAT.store(false, Ordering::Relaxed);
//     assert!(!retro_load_game(&game));
//     ACCEPT_FORMAT.store(true, Ordering::Relaxed);
//     assert!(retro_load_game(&game));

//     retro_run();
//     retro_run();
//     {
//         let captured = CAPTURED.lock().unwrap();
//         assert_eq!(captured.format, Some(PixelFormat::Xrgb8888));
//         assert_eq!(captured.polls, 2);
//         assert_eq!(captured.queries.len(), 16);
//         assert!(captured.queries.iter().all(|&(port, device, index, _)| {
//             port == 0 && device == libretro::RETRO_DEVICE_JOYPAD && index == 0
//         }));
//         assert!(
//             captured
//                 .queries
//                 .iter()
//                 .any(|&(_, _, _, id)| id == RETRO_DEVICE_ID_JOYPAD_A)
//         );
//         assert_eq!(captured.frames, vec![(WIDTH, HEIGHT, 1024, PALETTE[0]); 2]);
//         assert_eq!(captured.audio.len(), 2);
//         assert!((700..=810).contains(&captured.audio[0]));
//         assert!((797..=800).contains(&captured.audio[1]));
//         assert!(captured.stereo);
//     }
//     retro_set_controller_port_device(0, libretro::RETRO_DEVICE_NONE);
//     retro_reset();
//     retro_run();
//     assert_eq!(CAPTURED.lock().unwrap().queries.len(), 16);
//     retro_unload_game();
//     retro_deinit();
// }
