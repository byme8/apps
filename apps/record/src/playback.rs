use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{Arc, Mutex};

use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};
use cpal::{FromSample, SampleFormat, SizedSample};

use crate::audio::Pcm;
use crate::playback_voice::{Fades, Takeover, Voice, mix_voice};

const JOIN_FADE_SECONDS: f64 = 0.004;
const TAKEOVER_SECONDS: f64 = 0.010;
const NOT_DUE: u64 = u64::MAX;

#[derive(Default)]
struct Program {
    voices: Vec<Voice>,
    end: u64,
    fades: Fades,
}

pub struct Shared {
    program: Mutex<Program>,
    pos: AtomicU64,
    playing: AtomicBool,
    dead: AtomicBool,
    holds_program: AtomicBool,
    takeover_done: AtomicU64,
}

impl Default for Shared {
    fn default() -> Self {
        Self {
            program: Mutex::default(),
            pos: AtomicU64::new(0),
            playing: AtomicBool::new(false),
            dead: AtomicBool::new(false),
            holds_program: AtomicBool::new(false),
            takeover_done: AtomicU64::new(NOT_DUE),
        }
    }
}

impl Shared {
    fn swap(&self, program: Program) -> Program {
        std::mem::replace(&mut *self.program.lock().unwrap(), program)
    }

    pub fn play(&self, voices: Vec<Voice>, from: f64, to: f64, rate: u32) {
        let rate = rate as f64;
        let frames = |seconds: f64| ((rate * seconds) as u64).max(1);
        let program = Program {
            voices,
            end: (to * rate).max(0.0) as u64,
            fades: Fades {
                join: frames(JOIN_FADE_SECONDS),
                takeover: frames(TAKEOVER_SECONDS),
            },
        };
        self.playing.store(false, Ordering::SeqCst);
        let mut current = self.program.lock().unwrap();
        let old = std::mem::replace(&mut *current, program);
        self.takeover_done.store(NOT_DUE, Ordering::SeqCst);
        self.holds_program.store(true, Ordering::SeqCst);
        self.pos
            .store((from * rate).max(0.0) as u64, Ordering::SeqCst);
        self.playing.store(true, Ordering::SeqCst);
        drop(current);
        drop(old);
    }

    pub fn divide(&self, track: u64, halves: [Voice; 2]) {
        let mut program = self.program.lock().unwrap();
        let voices = &mut program.voices;
        let Some(at) = voices.iter().position(|voice| voice.track == track) else {
            return;
        };
        let whole = voices.remove(at);
        voices.extend(halves.map(|half| Voice {
            audio: whole.audio.clone(),
            takeover: whole.takeover.clone(),
            ..half
        }));
        drop(program);
        drop(whole);
    }

    pub fn stop(&self) {
        self.playing.store(false, Ordering::SeqCst);
        self.release();
    }

    fn release(&self) {
        if self.holds_program.swap(false, Ordering::SeqCst) {
            self.takeover_done.store(NOT_DUE, Ordering::SeqCst);
            drop(self.swap(Program::default()));
        }
    }

    pub fn replace(&self, track: u64, audio: Arc<Pcm>) {
        let mut program = self.program.lock().unwrap();
        let at = self.pos.load(Ordering::Acquire);
        let done = at + program.fades.takeover;
        let earlier = program
            .voices
            .iter_mut()
            .find(|voice| voice.track == track)
            .and_then(|voice| {
                let from = voice.audio.replace(audio);
                voice.takeover.replace(Takeover { from, at })
            });
        drop(program);
        self.takeover_done.store(done, Ordering::SeqCst);
        drop(earlier);
    }

    pub fn tidy(&self) {
        if !self.playing.load(Ordering::Acquire) {
            self.release();
            return;
        }
        if self.pos.load(Ordering::Acquire) < self.takeover_done.load(Ordering::Relaxed) {
            return;
        }
        self.takeover_done.store(NOT_DUE, Ordering::SeqCst);
        let mut program = self.program.lock().unwrap();
        let expired: Vec<Takeover> = program
            .voices
            .iter_mut()
            .filter_map(|voice| voice.takeover.take())
            .collect();
        drop(program);
        drop(expired);
    }

    pub fn position(&self) -> Option<u64> {
        self.playing
            .load(Ordering::Relaxed)
            .then(|| self.pos.load(Ordering::Relaxed))
    }

    pub fn fill(&self, out: &mut [f32], ch: usize) {
        if !self.playing.load(Ordering::Acquire) {
            return;
        }
        let Ok(program) = self.program.try_lock() else {
            return;
        };
        let pos = self.pos.load(Ordering::Acquire);
        let n = ((out.len() / ch) as u64).min(program.end.saturating_sub(pos)) as usize;
        for voice in &program.voices {
            mix_voice(voice, pos, &mut out[..n * ch], ch, program.fades);
        }
        self.pos.store(pos + n as u64, Ordering::Release);
        if pos + n as u64 >= program.end {
            self.playing.store(false, Ordering::Release);
        }
    }
}

#[cfg(test)]
mod tests;

pub struct Engine {
    pub rate: u32,
    shared: Arc<Shared>,
    _stream: cpal::Stream,
}

impl Engine {
    pub fn open() -> Result<Engine, String> {
        let device = cpal::default_host()
            .default_output_device()
            .ok_or("No playback device is available.")?;
        let supported = device
            .default_output_config()
            .map_err(|e| format!("The playback device cannot play: {e}"))?;
        let shared = Arc::new(Shared::default());
        let config = supported.config();
        let stream = match supported.sample_format() {
            SampleFormat::F32 => build::<f32>(&device, config, shared.clone()),
            SampleFormat::I16 => build::<i16>(&device, config, shared.clone()),
            SampleFormat::I32 => build::<i32>(&device, config, shared.clone()),
            SampleFormat::U16 => build::<u16>(&device, config, shared.clone()),
            other => Err(format!("Playback format {other} is not supported.")),
        }?;
        stream
            .play()
            .map_err(|e| format!("Playback could not start: {e}"))?;
        Ok(Engine {
            rate: supported.sample_rate(),
            shared,
            _stream: stream,
        })
    }

    pub fn dead(&self) -> bool {
        self.shared.dead.load(Ordering::Relaxed)
    }

    pub fn play(&self, voices: Vec<Voice>, from: f64, to: f64) {
        self.shared.play(voices, from, to, self.rate);
    }

    pub fn replace(&self, track: u64, audio: Arc<Pcm>) {
        self.shared.replace(track, audio);
    }

    pub fn divide(&self, track: u64, halves: [Voice; 2]) {
        self.shared.divide(track, halves);
    }

    pub fn tidy(&self) {
        self.shared.tidy();
    }

    pub fn stop(&self) {
        self.shared.stop();
    }

    pub fn position(&self) -> Option<f64> {
        self.shared
            .position()
            .map(|frame| frame as f64 / self.rate as f64)
    }
}

fn build<T: SizedSample + FromSample<f32>>(
    device: &cpal::Device,
    config: cpal::StreamConfig,
    shared: Arc<Shared>,
) -> Result<cpal::Stream, String> {
    let ch = config.channels as usize;
    let error_shared = shared.clone();
    let mut scratch: Vec<f32> = Vec::new();
    device
        .build_output_stream::<T, _, _>(
            config,
            move |out: &mut [T], _: &cpal::OutputCallbackInfo| {
                scratch.clear();
                scratch.resize(out.len(), 0.0);
                shared.fill(&mut scratch, ch);
                for (o, s) in out.iter_mut().zip(&scratch) {
                    *o = T::from_sample(s.clamp(-1.0, 1.0));
                }
            },
            move |_| {
                error_shared.playing.store(false, Ordering::Relaxed);
                error_shared.dead.store(true, Ordering::Relaxed);
            },
            None,
        )
        .map_err(|e| format!("Playback could not open: {e}"))
}
