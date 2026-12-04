use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{Arc, Mutex};

use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};
use cpal::{FromSample, SampleFormat, SizedSample};

use crate::audio::Pcm;

const JOIN_FADE_SECONDS: f64 = 0.004;

pub struct Voice {
    pub audio: Arc<Pcm>,
    pub spans: Vec<(u64, u64)>,
    pub offset: i64,
}

#[derive(Default)]
struct Program {
    voices: Vec<Voice>,
    end: u64,
    fade: u64,
}

#[derive(Default)]
struct Shared {
    program: Mutex<Program>,
    pos: AtomicU64,
    playing: AtomicBool,
    dead: AtomicBool,
}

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
        let rate = self.rate as f64;
        let program = Program {
            voices,
            end: (to * rate).max(0.0) as u64,
            fade: ((rate * JOIN_FADE_SECONDS) as u64).max(1),
        };
        self.shared.playing.store(false, Ordering::SeqCst);
        *self.shared.program.lock().unwrap() = program;
        self.shared
            .pos
            .store((from * rate).max(0.0) as u64, Ordering::SeqCst);
        self.shared.playing.store(true, Ordering::SeqCst);
    }

    pub fn stop(&self) {
        self.shared.playing.store(false, Ordering::SeqCst);
    }

    pub fn position(&self) -> Option<f64> {
        self.shared
            .playing
            .load(Ordering::Relaxed)
            .then(|| self.shared.pos.load(Ordering::Relaxed) as f64 / self.rate as f64)
    }
}

fn mix_voice(voice: &Voice, pos: u64, out: &mut [f32], ch: usize, fade: u64) {
    let frames = (out.len() / ch) as i64;
    let local = pos as i64 - voice.offset;
    let pc = voice.audio.channels.max(1) as usize;
    let samples = &voice.audio.samples;
    let available = (samples.len() / pc) as u64;
    let joined = voice.spans.len() > 1;
    let mut at = 0i64;
    for &(s, e) in &voice.spans {
        let len = e.saturating_sub(s) as i64;
        let (lo, hi) = (local.max(at), (local + frames).min(at + len));
        for t in lo..hi {
            let j = (t - at) as u64;
            let src = s + j;
            if src >= available {
                break;
            }
            let gain = if joined {
                let edge = j.min(len as u64 - 1 - j);
                (edge as f32 / fade as f32).min(1.0)
            } else {
                1.0
            };
            let o = (t - local) as usize * ch;
            let base = src as usize * pc;
            for c in 0..ch {
                out[o + c] += samples[base + c.min(pc - 1)] * gain;
            }
        }
        at += len;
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
                if shared.playing.load(Ordering::Acquire)
                    && let Ok(program) = shared.program.try_lock()
                {
                    let pos = shared.pos.load(Ordering::Acquire);
                    let n = ((out.len() / ch) as u64).min(program.end.saturating_sub(pos)) as usize;
                    for voice in &program.voices {
                        mix_voice(voice, pos, &mut scratch[..n * ch], ch, program.fade);
                    }
                    shared.pos.store(pos + n as u64, Ordering::Release);
                    if pos + n as u64 >= program.end {
                        shared.playing.store(false, Ordering::Release);
                    }
                }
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_voice_plays_its_spans_at_its_offset_with_faded_joins() {
        let audio = Arc::new(Pcm {
            rate: 100,
            channels: 1,
            samples: (0..100).map(|i| i as f32).collect(),
        });
        let voice = Voice {
            audio,
            spans: vec![(10, 20), (50, 60)],
            offset: 5,
        };
        let mut out = vec![0.0; 2 * 30];
        mix_voice(&voice, 0, &mut out, 2, 1);
        assert_eq!(&out[..10], &[0.0; 10]);
        assert_eq!((out[10], out[11]), (0.0, 0.0));
        assert_eq!((out[12], out[13]), (11.0, 11.0));
        assert_eq!(out[2 * 15 + 2], 51.0);
        assert_eq!(&out[2 * 25..], &[0.0; 10]);
    }
}
