mod files;
mod sound;
mod voice;

use std::f64::consts::TAU;

use ebur128::Mode;

use super::dynamics::factor;
use super::loudness::{measure, meter};
use super::render::Control;
use crate::audio::Pcm;
use crate::edit::Span;

pub const RATE: u32 = 48_000;

pub fn pcm(rate: u32, channels: u16, frames: usize, mut sample: impl FnMut(f64) -> f64) -> Pcm {
    let mut out = Pcm::new(rate, channels);
    for frame in 0..frames {
        let value = sample(frame as f64 / rate as f64) as f32;
        out.samples
            .extend(std::iter::repeat_n(value, channels as usize));
    }
    out
}

pub fn tone(hz: f64, db: f64, seconds: f64) -> Pcm {
    let amplitude = factor(db);
    pcm(RATE, 1, (seconds * RATE as f64) as usize, |t| {
        amplitude * (TAU * hz * t).sin()
    })
}

pub fn noise(db: f64) -> impl FnMut(f64) -> f64 {
    let amplitude = factor(db) * 3f64.sqrt();
    let mut state = 0x2545_f491_4f6c_dd1du64;
    move |_| {
        state ^= state << 13;
        state ^= state >> 7;
        state ^= state << 17;
        amplitude * ((state >> 11) as f64 / (1u64 << 52) as f64 - 1.0)
    }
}

pub fn joined(parts: &[&Pcm]) -> Pcm {
    let mut out = Pcm::new(parts[0].rate, parts[0].channels);
    for part in parts {
        out.samples.extend_from_slice(&part.samples);
    }
    out
}

pub fn whole(pcm: &Pcm) -> [Span; 1] {
    [Span {
        start: 0,
        end: pcm.frames(),
    }]
}

pub fn part(pcm: &Pcm, from: f64, to: f64) -> Pcm {
    let at = |s: f64| (s * pcm.rate as f64) as usize * pcm.channels as usize;
    Pcm {
        samples: pcm.samples[at(from)..at(to)].to_vec(),
        ..Pcm::new(pcm.rate, pcm.channels)
    }
}

pub fn rms_db(pcm: &Pcm) -> f64 {
    let energy: f64 = pcm.samples.iter().map(|s| (*s as f64).powi(2)).sum();
    10.0 * (energy / pcm.samples.len() as f64).log10()
}

pub fn lufs(pcm: &Pcm) -> f64 {
    measure(pcm, &whole(pcm), &Control::default())
        .unwrap()
        .unwrap()
}

pub fn true_peak_db(pcm: &Pcm) -> f64 {
    let mut meter = meter(pcm, Mode::TRUE_PEAK).unwrap();
    meter.add_frames_f32(&pcm.samples).unwrap();
    20.0 * meter.true_peak(0).unwrap().log10()
}
