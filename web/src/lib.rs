use nes_core::Nes;

use wasm_bindgen::prelude::*;

#[wasm_bindgen]
pub struct Emulator {
    nes: Nes,
}

// #[wasm_bindgen(inline_js = r#"
// export function warnUnknownOpcode(opcode, pc) {
//     console.warn("Unknown opcode and PC:", opcode, pc);
// }
// "#)]
// unsafe extern "C" {
//     #[wasm_bindgen(js_name = warnUnknownOpcode)]
//     fn warn_unknown_opcode(opcode: u16, pc: usize);
// }

#[wasm_bindgen]
impl Emulator {
    #[wasm_bindgen(constructor)]
    pub fn new(rom: &[u8]) -> Result<Emulator, JsError> {
        Ok(Emulator {
            nes: Nes::new(rom).map_err(JsError::new)?,
        })
    }

    pub fn reset(&mut self) {
        self.nes.reset();
    }
    pub fn set_keys(&mut self, value: u8) {
        self.nes.set_keys(value);
    }

    pub fn set_sample_rate(&mut self, hz: u32) {
        self.nes.set_sample_rate(hz);
    }

    pub fn audio_samples(&mut self) -> Vec<f32> {
        self.nes.drain_samples().collect()
    }

    pub fn frame(&self) -> Vec<u8> {
        self.nes.frame().to_vec()
    }

    pub fn step(&mut self) {
        self.nes.step();
    }

    pub fn take_frame_ready(&mut self) -> bool {
        self.nes.take_frame_ready()
    }

    pub fn audio_enable(&mut self, value: bool) {
        self.nes.audio_output_enabled(value);
    }
}
