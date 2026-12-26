use super::biquad::{Coefficients, HIGHEST_SHARE_OF_RATE, State};
use super::dynamics::{Smoother, decibels, factor};
use super::render::{BLOCK, Control, Failure};
use crate::audio::Pcm;

const ATTACK_MS: f64 = 1.0;
const RELEASE_MS: f64 = 60.0;

pub fn apply(
    pcm: &mut Pcm,
    from_hz: f64,
    to_hz: f64,
    threshold_db: f64,
    max_reduction_db: f64,
    control: &Control,
) -> Result<(), Failure> {
    let rate = pcm.rate.max(1) as f64;
    let high = to_hz.min(HIGHEST_SHARE_OF_RATE * rate);
    if from_hz >= high {
        return Ok(());
    }
    let centre = (from_hz * high).sqrt();
    let coefficients = Coefficients::band_pass(rate, centre, centre / (high - from_hz));
    let channels = pcm.channels.max(1) as usize;
    let mut states = vec![State::default(); channels];
    let mut bands = vec![0.0f64; channels];
    let mut smoother = Smoother::new(ATTACK_MS, RELEASE_MS, rate);
    for block in pcm.samples.chunks_mut(BLOCK * channels) {
        control.check()?;
        for frame in block.chunks_mut(channels) {
            let mut peak = 0.0f64;
            for ((sample, state), band) in frame.iter().zip(&mut states).zip(&mut bands) {
                *band = state.step(&coefficients, *sample as f64);
                peak = peak.max(band.abs());
            }
            let over = (decibels(peak) - threshold_db).clamp(0.0, max_reduction_db);
            let reduction = smoother.step(over);
            if reduction > 0.0 {
                let share = factor(-reduction) - 1.0;
                for (sample, band) in frame.iter_mut().zip(&bands) {
                    *sample = (*sample as f64 + share * band) as f32;
                }
            }
        }
        states.iter_mut().for_each(State::settle);
    }
    Ok(())
}
