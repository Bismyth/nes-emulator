import { Emulator } from "./wasm/nes_web";
import "./style.css";

const WIDTH = 256;
const HEIGHT = 240;
const FRAME_INTERVAL = 1000 / ((1_789_773 * 3) / (341 * 262));
const PALETTE = [
  0x666666, 0x002a88, 0x1412a7, 0x3b00a4, 0x5c007e, 0x6e0040, 0x6c0600,
  0x561d00, 0x333500, 0x0b4800, 0x005200, 0x004f08, 0x00404d, 0x000000,
  0x000000, 0x000000, 0xadadad, 0x155fd9, 0x4240ff, 0x7527fe, 0xa01acc,
  0xb71e7b, 0xb53120, 0x994e00, 0x6b6d00, 0x388700, 0x0c9300, 0x008f32,
  0x007c8d, 0x000000, 0x000000, 0x000000, 0xfffeff, 0x64b0ff, 0x9290ff,
  0xc676ff, 0xf36aff, 0xfe6ecc, 0xfe8170, 0xea9e22, 0xbcbe00, 0x88d800,
  0x5ce430, 0x45e082, 0x48cdde, 0x4f4f4f, 0x000000, 0x000000, 0xfffeff,
  0xc0dfff, 0xd3d2ff, 0xe8c8ff, 0xfbc2ff, 0xfec4ea, 0xfeccc5, 0xf7d8a5,
  0xe4e594, 0xcfef96, 0xbdf4ab, 0xb3f3cc, 0xb5ebf2, 0xb8b8b8, 0x000000,
  0x000000,
];

const KEY_MAPPING: Record<string, number | undefined> = {
  KeyZ: 0,
  KeyX: 1,
  ShiftRight: 2,
  Enter: 3,
  ArrowUp: 4,
  ArrowDown: 5,
  ArrowLeft: 6,
  ArrowRight: 7,
};

const keys_pressed = Array(8).fill(false);

window.addEventListener("keydown", (e) => {
  e.preventDefault();
  if (Object.hasOwn(KEY_MAPPING, e.code)) {
    keys_pressed[KEY_MAPPING[e.code]!] = true;
  }
});

window.addEventListener("keyup", (e) => {
  e.preventDefault();
  if (Object.hasOwn(KEY_MAPPING, e.code)) {
    keys_pressed[KEY_MAPPING[e.code]!] = false;
  }
});

function poll_keys(): number {
  return keys_pressed.reduce((acc, val, index) => acc | (val << index), 0);
}

export function startFrameRendering(
  emulator: Emulator,
  audioContext: AudioContext,
): () => void {
  const canvas = document.querySelector<HTMLCanvasElement>("#screen");
  if (!canvas) throw new Error("Screen canvas not found");

  const context = canvas.getContext("2d");
  if (!context) throw new Error("Canvas 2D context is unavailable");
  const renderContext = context;

  const image = context.createImageData(WIDTH, HEIGHT);
  let previousTime: number | undefined;
  let elapsed = FRAME_INTERVAL;
  let requestId: number;

  function render(time: number) {
    if (previousTime !== undefined) {
      elapsed += Math.min(time - previousTime, 100);
    }
    previousTime = time;

    let frameReady = false;
    while (elapsed >= FRAME_INTERVAL) {
      while (!emulator.take_frame_ready()) emulator.step();
      elapsed -= FRAME_INTERVAL;
      frameReady = true;
    }

    if (frameReady) {
      emulator.set_keys(poll_keys());
      const frame = emulator.frame();
      if (frame.length !== WIDTH * HEIGHT) {
        throw new Error(`Unexpected frame size: ${frame.length}`);
      }
      for (let i = 0; i < frame.length; i++) {
        const color = PALETTE[frame[i]];
        if (color === undefined)
          throw new Error(`Invalid palette index: ${frame[i]}`);
        const pixel = i * 4;
        image.data[pixel] = (color >> 16) & 0xff;
        image.data[pixel + 1] = (color >> 8) & 0xff;
        image.data[pixel + 2] = color & 0xff;
        image.data[pixel + 3] = 255;
      }
      renderContext.putImageData(image, 0, 0);

      const samples = emulator.audio_samples();

      if (samples.length > 0) {
        const buffer = audioContext.createBuffer(
          1,
          samples.length,
          audioContext.sampleRate,
        );
        buffer.getChannelData(0).set(samples);

        const source = audioContext.createBufferSource();
        source.buffer = buffer;
        source.connect(audioContext.destination);
        const startTime = Math.max(nextAudioTime, audioContext.currentTime);
        source.start(startTime);
        nextAudioTime = startTime + buffer.duration;
      }
    }

    requestId = requestAnimationFrame(render);
  }

  requestId = requestAnimationFrame(render);
  return () => cancelAnimationFrame(requestId);
}

const romInput = document.querySelector<HTMLInputElement>("#rom");
const errorMessage = document.querySelector<HTMLDivElement>("#error");
if (!romInput || !errorMessage)
  throw new Error("ROM picker elements not found");

let currentEmulator: Emulator | undefined;
let stopRendering: (() => void) | undefined;
let audioContext: AudioContext | undefined;
let nextAudioTime = 0;
let selection = 0;

romInput.addEventListener("change", async () => {
  const file = romInput.files?.[0];
  if (!file) return;
  romInput.value = "";
  const currentSelection = ++selection;
  errorMessage.textContent = "";

  try {
    const context = (audioContext ??= new AudioContext());
    await context.resume();

    const rom = new Uint8Array(await file.arrayBuffer());
    if (currentSelection !== selection) return;

    const emulator = new Emulator(rom);
    emulator.set_sample_rate(context.sampleRate);
    emulator.audio_enable(true);
    let stop: () => void;
    try {
      emulator.reset();
      nextAudioTime = context.currentTime;
      stop = startFrameRendering(emulator, context);
    } catch (error) {
      emulator.free();
      throw error;
    }

    stopRendering?.();
    currentEmulator?.free();
    currentEmulator = emulator;
    stopRendering = stop;
  } catch (error) {
    if (currentSelection !== selection) return;
    console.error("Failed to load ROM:", error);
    errorMessage.textContent = `Failed to load ROM: ${error instanceof Error ? error.message : String(error)}`;
  }
});
