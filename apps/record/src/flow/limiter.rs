use std::collections::VecDeque;
use std::f64::consts::PI;

use super::render::{BLOCK, Control, Failure};
use crate::audio::Pcm;

const LOOKAHEAD_SECONDS: f64 = 0.005;
const OVERSAMPLING: usize = 4;
const REACH: usize = 6;
const TAPS: usize = 2 * REACH + 1;
const TOLERANCE: f32 = 1.0005;
const PASSES: usize = 3;

type Kernels = [[f32; TAPS]; OVERSAMPLING - 1];

fn kernels() -> Kernels {
    let half = (REACH * OVERSAMPLING) as f64;
    let mut kernels = [[0.0; TAPS]; OVERSAMPLING - 1];
    for (phase, kernel) in kernels.iter_mut().enumerate() {
        for (i, tap) in kernel.iter_mut().enumerate() {
            let k = REACH as f64 - i as f64;
            let m = k * OVERSAMPLING as f64 + (phase + 1) as f64;
            if m.abs() < half {
                let x = PI * m / OVERSAMPLING as f64;
                *tap = (x.sin() / x * 0.5 * (1.0 + (PI * m / half).cos())) as f32;
            }
        }
    }
    kernels
}

struct Detector {
    kernels: Kernels,
    quiet: f32,
}

impl Detector {
    fn new(ceiling: f32) -> Self {
        let kernels = kernels();
        let boost = kernels
            .iter()
            .map(|k| k.iter().map(|t| t.abs()).sum::<f32>())
            .fold(1.0, f32::max);
        Self {
            kernels,
            quiet: ceiling / boost,
        }
    }

    fn between(&self, pcm: &Pcm, channels: usize, frame: usize) -> f32 {
        let mut peak = 0.0f32;
        for channel in 0..channels {
            let mut window = [0.0f32; TAPS];
            for (i, slot) in window.iter_mut().enumerate() {
                if let Some(at) = (frame + i).checked_sub(REACH) {
                    *slot = pcm
                        .samples
                        .get(at * channels + channel)
                        .copied()
                        .unwrap_or(0.0);
                }
            }
            for kernel in &self.kernels {
                let y: f32 = window.iter().zip(kernel).map(|(x, h)| x * h).sum();
                peak = peak.max(y.abs());
            }
        }
        peak
    }

    fn scan(
        &self,
        pcm: &Pcm,
        control: &Control,
        mut found: impl FnMut(usize, f32),
    ) -> Result<(), Failure> {
        let channels = pcm.channels.max(1) as usize;
        let frames = pcm.samples.len() / channels;
        let level = |frame: usize| {
            pcm.samples[frame * channels..(frame + 1) * channels]
                .iter()
                .fold(0.0f32, |peak, s| peak.max(s.abs()))
        };
        let mut loud_until = None;
        for frame in 0..REACH.min(frames) {
            if level(frame) > self.quiet {
                loud_until = Some(frame + REACH + 1);
            }
        }
        let mut before = 0.0;
        for frame in 0..frames {
            if frame % BLOCK == 0 {
                control.check()?;
            }
            let ahead = frame + REACH;
            if ahead < frames && level(ahead) > self.quiet {
                loud_until = Some(ahead + REACH + 1);
            }
            // PERF: the interpolation can pass the ceiling only near a loud sample.
            if loud_until.is_none_or(|until| frame > until) {
                before = 0.0;
                continue;
            }
            let after = self.between(pcm, channels, frame);
            found(frame, level(frame).max(before).max(after));
            before = after;
        }
        Ok(())
    }

    fn peak(&self, pcm: &Pcm, control: &Control) -> Result<f32, Failure> {
        let mut peak = 0.0f32;
        self.scan(pcm, control, |_, level| peak = peak.max(level))?;
        Ok(peak)
    }
}

fn hold(gain: &mut [f32], reach: usize) {
    let mut lowest: VecDeque<(usize, f32)> = VecDeque::new();
    let mut next = 0;
    for at in 0..gain.len() {
        while next < gain.len() && next <= at + reach {
            let value = gain[next];
            while lowest.back().is_some_and(|&(_, v)| v >= value) {
                lowest.pop_back();
            }
            lowest.push_back((next, value));
            next += 1;
        }
        while lowest.front().is_some_and(|&(i, _)| i < at) {
            lowest.pop_front();
        }
        gain[at] = lowest.front().map_or(1.0, |&(_, v)| v);
    }
}

fn release(gain: &mut [f32], share: f64) {
    let mut level = gain.first().copied().unwrap_or(1.0) as f64;
    for value in gain {
        let held = *value as f64;
        level = if held < level {
            held
        } else {
            level + share * (held - level)
        };
        *value = level as f32;
    }
}

fn average(gain: &mut [f32], length: usize) {
    let first = gain.first().copied().unwrap_or(1.0);
    let mut history = vec![first; length];
    let mut sum = first as f64 * length as f64;
    for (at, value) in gain.iter_mut().enumerate() {
        let slot = &mut history[at % length];
        sum += *value as f64 - *slot as f64;
        *slot = *value;
        *value = (sum / length as f64) as f32;
    }
}

pub fn apply(
    pcm: &mut Pcm,
    ceiling_dbtp: f64,
    release_ms: f64,
    control: &Control,
) -> Result<(), Failure> {
    let ceiling = 10f64.powf(ceiling_dbtp / 20.0) as f32;
    let rate = pcm.rate.max(1) as f64;
    let channels = pcm.channels.max(1) as usize;
    let frames = pcm.samples.len() / channels;
    let lookahead = ((rate * LOOKAHEAD_SECONDS).round() as usize).max(2);
    let share = 1.0 - (-1.0 / (release_ms / 1000.0 * rate)).exp();
    let detector = Detector::new(ceiling);
    for pass in 0..PASSES {
        let allowed = if pass == 0 {
            ceiling
        } else {
            ceiling * TOLERANCE
        };
        let mut gain = vec![1.0f32; frames];
        let mut peak = 0.0f32;
        detector.scan(pcm, control, |frame, level| {
            peak = peak.max(level);
            gain[frame] = (ceiling / level).min(1.0);
        })?;
        if peak <= allowed {
            return Ok(());
        }
        hold(&mut gain, lookahead);
        control.check()?;
        release(&mut gain, share);
        control.check()?;
        average(&mut gain, lookahead / 2 + 1);
        average(&mut gain, lookahead - lookahead / 2 + 1);
        control.check()?;
        for (frame, gain) in pcm.samples.chunks_exact_mut(channels).zip(&gain) {
            for sample in frame {
                *sample *= gain;
            }
        }
    }
    let peak = detector.peak(pcm, control)?;
    if peak > ceiling * TOLERANCE {
        let gain = ceiling / peak;
        pcm.samples.iter_mut().for_each(|s| *s *= gain);
    }
    Ok(())
}
