const LOW_WATER_SECONDS = 0.025;
const TARGET_SECONDS = 0.05;
const REFILL_INTERVAL_MS = 10;
const MAX_FRAMES_PER_REFILL = 6;
const MAX_STEPS_PER_FRAME = 120_000;

interface AudioEmulator {
  set_keys(value: number): void;
  step(): void;
  take_frame_ready(): boolean;
  audio_samples(): Float32Array;
  frame(): Uint8Array;
}

export function startAudioSession(
  emulator: AudioEmulator,
  audioContext: AudioContext,
  pollKeys: () => number,
  onFrame: (frame: Uint8Array) => void,
  onError: (error: unknown) => void,
  onStatus: (message: string) => void,
): () => void {
  if (audioContext.state === "closed") {
    throw new Error("Audio context is closed");
  }

  let nextAudioTime = 0;
  let primed = false;
  let stopped = false;
  let timer: number | undefined;
  let underruns = 0;
  const sources = new Set<AudioBufferSourceNode>();

  function recoverUnderrun(now: number) {
    if (primed && nextAudioTime < now) {
      underruns++;
      console.warn(`Audio underrun (total: ${underruns})`);
      nextAudioTime = now;
    }
  }

  function clearAudio() {
    if (timer !== undefined) {
      clearTimeout(timer);
      timer = undefined;
    }
    for (const source of sources) {
      source.onended = null;
      source.stop();
      source.disconnect();
    }
    sources.clear();
    primed = false;
    nextAudioTime = audioContext.currentTime;
  }

  function stop() {
    if (stopped) return;
    stopped = true;
    document.removeEventListener("visibilitychange", updatePlayback);
    audioContext.removeEventListener("statechange", updatePlayback);
    clearAudio();
  }

  function refill() {
    timer = undefined;
    try {
      if (stopped || document.hidden || audioContext.state !== "running") return;
      const now = audioContext.currentTime;
      recoverUnderrun(now);

      if (!primed || nextAudioTime - now < LOW_WATER_SECONDS) {
        let frameReady = false;
        for (let i = 0; i < MAX_FRAMES_PER_REFILL; i++) {
          if (primed && nextAudioTime - audioContext.currentTime >= TARGET_SECONDS)
            break;

          emulator.set_keys(pollKeys());
          let steps = 0;
          while (!emulator.take_frame_ready()) {
            if (steps++ >= MAX_STEPS_PER_FRAME) {
              throw new Error("Emulator did not produce a frame");
            }
            emulator.step();
          }

          const samples = emulator.audio_samples();
          if (samples.length === 0) {
            throw new Error("Emulator produced a frame without audio samples");
          }
          const buffer = audioContext.createBuffer(
            1,
            samples.length,
            audioContext.sampleRate,
          );
          buffer.getChannelData(0).set(samples);
          const source = audioContext.createBufferSource();
          source.buffer = buffer;
          source.connect(audioContext.destination);
          source.onended = () => {
            sources.delete(source);
            source.disconnect();
          };
          const currentTime = audioContext.currentTime;
          recoverUnderrun(currentTime);
          const startTime = Math.max(nextAudioTime, currentTime);
          try {
            source.start(startTime);
          } catch (error) {
            source.disconnect();
            throw error;
          }
          sources.add(source);
          nextAudioTime = startTime + buffer.duration;
          primed = true;
          frameReady = true;
        }
        if (frameReady) onFrame(emulator.frame());
      }
      timer = window.setTimeout(refill, REFILL_INTERVAL_MS);
    } catch (error) {
      stop();
      onError(error);
    }
  }

  function updatePlayback() {
    if (stopped) return;
    if (audioContext.state === "closed") {
      stop();
      onError(new Error("Audio context is closed"));
    } else if (document.hidden || audioContext.state !== "running") {
      clearAudio();
      onStatus(
        document.hidden ? "" : "Audio is paused. Select a ROM to resume.",
      );
    } else {
      onStatus("");
      if (timer === undefined) timer = window.setTimeout(refill, 0);
    }
  }

  document.addEventListener("visibilitychange", updatePlayback);
  audioContext.addEventListener("statechange", updatePlayback);
  updatePlayback();
  return stop;
}
