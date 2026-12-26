use std::sync::Arc;
use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};

use super::dynamics::Compressor;
use super::{Filter, Kind, biquad, de_esser, denoise, eq, gain, leveler, limiter, loudness};
use crate::audio::Pcm;
use crate::edit::Span;

pub const BLOCK: usize = 65_536;

#[derive(Default)]
pub struct Control {
    cancelled: AtomicBool,
    percent: AtomicU32,
}

impl Control {
    pub fn cancel(&self) {
        self.cancelled.store(true, Ordering::Relaxed);
    }

    pub fn is_cancelled(&self) -> bool {
        self.cancelled.load(Ordering::Relaxed)
    }

    pub fn check(&self) -> Result<(), Failure> {
        if self.is_cancelled() {
            Err(Failure::Cancelled)
        } else {
            Ok(())
        }
    }

    pub fn progress(&self, percent: u32) {
        self.percent.store(percent, Ordering::Relaxed);
    }

    pub fn percent(&self) -> u32 {
        self.percent.load(Ordering::Relaxed)
    }
}

#[derive(Debug)]
pub enum Failure {
    Cancelled,
    Failed(String),
}

fn apply<'a>(
    pcm: &mut Pcm,
    kind: &Kind,
    kept: &[Span],
    models: &mut impl Iterator<Item = &'a Arc<Pcm>>,
    control: &Control,
) -> Result<(), Failure> {
    match *kind {
        Kind::HighPass {
            frequency_hz,
            slope_db_per_octave,
        } => biquad::high_pass(pcm, frequency_hz, slope_db_per_octave, control),
        Kind::Denoise { max_reduction_db } if max_reduction_db > 0.0 => {
            let wet = models
                .next()
                .ok_or_else(|| Failure::Failed("the noise reduction has no result".into()))?;
            denoise::mix(pcm, wet, max_reduction_db, control)
        }
        Kind::Denoise { .. } => Ok(()),
        Kind::Loudness {
            target_lufs,
            max_gain_db,
        } => loudness::apply(pcm, kept, target_lufs, max_gain_db, control),
        Kind::Leveler {
            target_lufs,
            range_db,
        } => leveler::apply(pcm, kept, target_lufs, range_db, control),
        Kind::Eq { ref bands } => eq::apply(pcm, bands, control),
        Kind::DeEsser {
            from_hz,
            to_hz,
            threshold_db,
            max_reduction_db,
        } => de_esser::apply(pcm, from_hz, to_hz, threshold_db, max_reduction_db, control),
        Kind::Compressor {
            threshold_db,
            ratio,
            knee_db,
            attack_ms,
            release_ms,
            makeup_db,
        } => Compressor {
            threshold_db,
            ratio,
            knee_db,
            attack_ms,
            release_ms,
            makeup_db,
        }
        .apply(pcm, control),
        Kind::Gain { gain_db } => gain::apply(pcm, gain_db, control),
        Kind::Limiter {
            ceiling_dbtp,
            release_ms,
        } => limiter::apply(pcm, ceiling_dbtp, release_ms, control),
    }
}

pub fn render(
    source: &Pcm,
    filters: &[Filter],
    kept: &[Span],
    models: &[Arc<Pcm>],
    control: &Control,
) -> Result<Pcm, Failure> {
    let mut pcm = source.clone();
    let mut models = models.iter();
    for filter in filters.iter().filter(|f| f.enabled) {
        control.check()?;
        apply(&mut pcm, &filter.kind, kept, &mut models, control)?;
    }
    if pcm.samples.len() != source.samples.len() {
        return Err(Failure::Failed("the result has another length".into()));
    }
    if !pcm.samples.iter().all(|s| s.is_finite()) {
        return Err(Failure::Failed("the result is not finite".into()));
    }
    Ok(pcm)
}
