use std::f64::consts::PI;

use ebur128::Mode;

use super::dynamics::factor;
use super::loudness::{failed, kept_samples, meter};
use super::render::{BLOCK, Control, Failure};
use crate::audio::Pcm;
use crate::edit::Span;

const HOPS_PER_SECOND: usize = 10;
const WINDOW_HOPS: usize = 4;
const REACH_HOPS: usize = 15;
const LOUD_PERCENTILE: f64 = 0.95;
const GATE_BELOW_LOUD: f64 = 30.0;
const LOWEST_GATE: f64 = -70.0;
const LOUDNESS_OFFSET: f64 = -0.691;

struct Hop {
    end: usize,
    loudness: f64,
}

struct Point {
    frame: usize,
    gain_db: f64,
}

fn momentary(pcm: &Pcm, kept: &[Span], control: &Control) -> Result<Vec<Hop>, Failure> {
    let channels = pcm.channels.max(1) as usize;
    let rate = pcm.rate as usize;
    let mut meter = meter(pcm, Mode::M)?;
    let mut hops = Vec::new();
    let (mut fed, mut count) = (0, 1);
    for mut samples in kept_samples(pcm, kept) {
        while !samples.is_empty() {
            let end = (count * rate).div_ceil(HOPS_PER_SECOND);
            let take = (end - fed).min(samples.len() / channels);
            let (head, tail) = samples.split_at(take * channels);
            meter.add_frames_f32(head).map_err(failed)?;
            samples = tail;
            fed += take;
            if fed == end {
                control.check()?;
                if count >= WINDOW_HOPS {
                    let loudness = meter.loudness_momentary().map_err(failed)?;
                    hops.push(Hop { end, loudness });
                }
                count += 1;
            }
        }
    }
    Ok(hops)
}

fn gate(hops: &[Hop]) -> f64 {
    let mut levels: Vec<f64> = hops
        .iter()
        .map(|hop| hop.loudness)
        .filter(|level| level.is_finite())
        .collect();
    levels.sort_by(f64::total_cmp);
    let at = (levels.len().saturating_sub(1) as f64 * LOUD_PERCENTILE).round() as usize;
    let loud = levels.get(at).copied().unwrap_or(LOWEST_GATE);
    LOWEST_GATE.max(loud - GATE_BELOW_LOUD)
}

fn drop_partly_filled_windows(energies: &mut [Option<f64>]) {
    let count = energies.len();
    let mut end = 0;
    for run in energies.chunk_by_mut(|a, b| a.is_some() == b.is_some()) {
        let head = if end == 0 { 0 } else { WINDOW_HOPS - 1 };
        end += run.len();
        let tail = if end == count { 0 } else { WINDOW_HOPS - 1 };
        if run.len() > head + tail {
            let filled = head..run.len() - tail;
            for (i, energy) in run.iter_mut().enumerate() {
                *energy = energy.filter(|_| filled.contains(&i));
            }
        } else {
            let loudest = run.iter().flatten().copied().fold(0.0, f64::max);
            for energy in run {
                *energy = energy.filter(|energy| *energy == loudest);
            }
        }
    }
}

fn local_level(energies: &[Option<f64>], at: usize) -> Option<f64> {
    let first = at.saturating_sub(REACH_HOPS);
    let last = (at + REACH_HOPS).min(energies.len() - 1);
    let (mut sum, mut weights) = (0.0, 0.0);
    for (i, energy) in energies.iter().enumerate().take(last + 1).skip(first) {
        if let Some(energy) = energy {
            let distance = i.abs_diff(at) as f64 / (REACH_HOPS + 1) as f64;
            let weight = 0.5 * (1.0 + (PI * distance).cos());
            sum += weight * energy;
            weights += weight;
        }
    }
    (weights > 0.0).then(|| LOUDNESS_OFFSET + 10.0 * (sum / weights).log10())
}

fn source_frame(kept: &[Span], joined: usize) -> usize {
    let mut before = 0;
    for span in kept {
        let length = span.len() as usize;
        if joined < before + length {
            return span.start as usize + joined - before;
        }
        before += length;
    }
    kept.last().map_or(0, |span| span.end as usize)
}

fn points(hops: &[Hop], kept: &[Span], rate: usize, target: f64, range: f64) -> Vec<Point> {
    let gate = gate(hops);
    let mut energies: Vec<Option<f64>> = hops
        .iter()
        .map(|hop| hop.loudness)
        .map(|level| (level > gate).then(|| 10f64.powf((level - LOUDNESS_OFFSET) / 10.0)))
        .collect();
    drop_partly_filled_windows(&mut energies);
    let half_window = WINDOW_HOPS * rate / HOPS_PER_SECOND / 2;
    hops.iter()
        .enumerate()
        .filter_map(|(i, hop)| {
            Some(Point {
                frame: source_frame(kept, hop.end - half_window),
                gain_db: (target - local_level(&energies, i)?).clamp(-range, range),
            })
        })
        .collect()
}

fn gain_at(points: &[Point], next: usize, frame: usize) -> f64 {
    let after = points.get(next);
    let before = next.checked_sub(1).map(|i| &points[i]);
    match (before, after) {
        (Some(a), Some(b)) => {
            let share = (frame - a.frame) as f64 / (b.frame - a.frame) as f64;
            a.gain_db + share * (b.gain_db - a.gain_db)
        }
        (Some(only), None) | (None, Some(only)) => only.gain_db,
        (None, None) => 0.0,
    }
}

pub struct Levels(Vec<Point>);

impl Levels {
    pub fn measure(
        pcm: &Pcm,
        kept: &[Span],
        target: f64,
        range: f64,
        control: &Control,
    ) -> Result<Self, Failure> {
        let hops = momentary(pcm, kept, control)?;
        Ok(Self(points(&hops, kept, pcm.rate as usize, target, range)))
    }

    pub fn inverted(self) -> Self {
        let invert = |point: Point| Point {
            gain_db: -point.gain_db,
            ..point
        };
        Self(self.0.into_iter().map(invert).collect())
    }

    pub fn apply(&self, pcm: &mut Pcm, control: &Control) -> Result<(), Failure> {
        let points = &self.0;
        if points.is_empty() {
            return Ok(());
        }
        let channels = pcm.channels.max(1) as usize;
        let mut next = 0;
        for (frame, samples) in pcm.samples.chunks_mut(channels).enumerate() {
            if frame % BLOCK == 0 {
                control.check()?;
            }
            while points.get(next).is_some_and(|point| point.frame <= frame) {
                next += 1;
            }
            let gain = factor(gain_at(points, next, frame)) as f32;
            for sample in samples {
                *sample *= gain;
            }
        }
        Ok(())
    }
}

pub fn apply(
    pcm: &mut Pcm,
    kept: &[Span],
    target: f64,
    range: f64,
    control: &Control,
) -> Result<(), Failure> {
    Levels::measure(pcm, kept, target, range, control)?.apply(pcm, control)
}
