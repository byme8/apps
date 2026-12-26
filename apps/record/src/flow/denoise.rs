use df::tract::{DfParams, DfTract, RuntimeParams};
use ndarray::Array2;

use super::dynamics::factor;
use super::leveler::Levels;
use super::render::{BLOCK, Control, Failure};
use crate::audio::Pcm;
use crate::edit::Span;

const MODEL_LUFS: f64 = -24.0;
const MODEL_RANGE_DB: f64 = 40.0;
const NO_LIMIT_DB: f32 = 100.0;
const MIN_DB: f32 = -15.0;
const MAX_ERB_DB: f32 = 35.0;
const MAX_DF_DB: f32 = 35.0;
const HOPS_PER_SECOND: usize = 100;
const RELEASE_DB_PER_SECOND: f64 = 60.0;
const SILENT_POWER: f64 = 1e-12;

fn resample(pcm: Pcm, rate: u32, control: &Control) -> Result<Pcm, Failure> {
    control.check()?;
    let resampled = pcm.resample(rate).map_err(Failure::Failed)?;
    control.check()?;
    Ok(resampled)
}

fn run(input: &Pcm, model: &mut DfTract, control: &Control) -> Result<Pcm, Failure> {
    let (channels, hop) = (model.ch, model.hop_size);
    let delay = model.fft_size - hop + model.lookahead * hop;
    let frames = input.samples.len() / channels;
    let blocks = (frames + delay).div_ceil(hop);
    let mut noisy = Array2::<f32>::zeros((channels, hop));
    let mut quiet = Array2::<f32>::zeros((channels, hop));
    let mut output = Pcm {
        samples: vec![0.0; frames * channels],
        ..Pcm::new(input.rate, input.channels)
    };
    for block in 0..blocks {
        control.check()?;
        control.progress((block * 100 / blocks) as u32);
        let start = block * hop;
        for ((channel, i), slot) in noisy.indexed_iter_mut() {
            let at = (start + i) * channels + channel;
            *slot = input.samples.get(at).copied().unwrap_or(0.0);
        }
        model
            .process(noisy.view(), quiet.view_mut())
            .map_err(|e| Failure::Failed(format!("noise reduction stopped: {e:#}")))?;
        for ((channel, i), sample) in quiet.indexed_iter() {
            if let Some(frame) = (start + i).checked_sub(delay)
                && frame < frames
            {
                output.samples[frame * channels + channel] = *sample;
            }
        }
    }
    Ok(output)
}

pub fn clean(mut pcm: Pcm, control: &Control) -> Result<Pcm, Failure> {
    if pcm.samples.is_empty() {
        return Ok(pcm);
    }
    let channels = pcm.channels.max(1) as usize;
    let params = RuntimeParams::default_with_ch(channels)
        .with_atten_lim(NO_LIMIT_DB)
        .with_thresholds(MIN_DB, MAX_ERB_DB, MAX_DF_DB);
    let mut model = DfTract::new(DfParams::default(), &params)
        .map_err(|e| Failure::Failed(format!("noise reduction could not start: {e:#}")))?;
    let (rate, length) = (pcm.rate, pcm.samples.len());
    let whole = [Span {
        start: 0,
        end: pcm.frames(),
    }];
    let levels = Levels::measure(&pcm, &whole, MODEL_LUFS, MODEL_RANGE_DB, control)?;
    levels.apply(&mut pcm, control)?;
    let input = resample(pcm, model.sr as u32, control)?;
    let output = run(&input, &mut model, control)?;
    let mut wet = resample(output, rate, control)?;
    wet.samples.resize(length, 0.0);
    levels.inverted().apply(&mut wet, control)?;
    Ok(wet)
}

#[derive(Default)]
struct Energies {
    dry: f64,
    wet: f64,
    cross: f64,
    difference: f64,
}

impl Energies {
    fn of(dry: &[f32], wet: &[f32]) -> Self {
        let mut sums = Self::default();
        for (dry, wet) in dry.iter().zip(wet) {
            let (dry, wet) = (*dry as f64, *wet as f64);
            let difference = dry - wet;
            sums.dry += dry * dry;
            sums.wet += wet * wet;
            sums.cross += wet * difference;
            sums.difference += difference * difference;
        }
        sums
    }

    fn ratio(&self, share: f64) -> f64 {
        let mixed = self.wet + share * (2.0 * self.cross + share * self.difference);
        (mixed.max(0.0) / self.dry).sqrt()
    }

    fn share_for(&self, ratio: f64, floor: f64) -> f64 {
        if self.difference <= 0.0 {
            return floor;
        }
        let missing = ratio * ratio * self.dry - self.wet;
        let root = (self.cross * self.cross + self.difference * missing).max(0.0);
        ((root.sqrt() - self.cross) / self.difference).clamp(floor, 1.0)
    }
}

fn dry_shares(dry: &Pcm, wet: &Pcm, hop: usize, floor: f64) -> Vec<f32> {
    let release = factor(-RELEASE_DB_PER_SECOND / HOPS_PER_SECOND as f64);
    let mut held = 0.0f64;
    dry.samples
        .chunks(hop)
        .zip(wet.samples.chunks(hop))
        .map(|(dry, wet)| {
            let energies = Energies::of(dry, wet);
            if energies.dry <= SILENT_POWER * dry.len() as f64 {
                return floor as f32;
            }
            let reached = energies.ratio(floor);
            held = reached.max(held * release).min(1.0);
            let share = if held > reached {
                energies.share_for(held, floor)
            } else {
                floor
            };
            share as f32
        })
        .collect()
}

pub fn mix(
    dry: &mut Pcm,
    wet: &Pcm,
    max_reduction_db: f64,
    control: &Control,
) -> Result<(), Failure> {
    if dry.samples.len() != wet.samples.len() {
        return Err(Failure::Failed(
            "the noise reduction has another length".into(),
        ));
    }
    let channels = dry.channels.max(1) as usize;
    let hop = (dry.rate as usize / HOPS_PER_SECOND).max(1);
    control.check()?;
    let shares = dry_shares(dry, wet, hop * channels, factor(-max_reduction_db));
    let share_at = |hop: usize| shares[hop.min(shares.len() - 1)];
    let frames = dry
        .samples
        .chunks_mut(channels)
        .zip(wet.samples.chunks(channels));
    for (frame, (dry, wet)) in frames.enumerate() {
        if frame % BLOCK == 0 {
            control.check()?;
        }
        let from_centre = frame + hop - hop / 2;
        let after = from_centre / hop;
        let before = share_at(after.saturating_sub(1));
        let position = (from_centre % hop) as f32 / hop as f32;
        let share = before + position * (share_at(after) - before);
        for (dry, wet) in dry.iter_mut().zip(wet) {
            *dry = wet + share * (*dry - wet);
        }
    }
    Ok(())
}
