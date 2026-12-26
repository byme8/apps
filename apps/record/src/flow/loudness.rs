use ebur128::{Channel, EbuR128, Mode};

use super::gain;
use super::render::{BLOCK, Control, Failure};
use crate::audio::Pcm;
use crate::edit::Span;

pub fn failed(error: ebur128::Error) -> Failure {
    Failure::Failed(format!("loudness could not be measured: {error}"))
}

pub fn meter(pcm: &Pcm, mode: Mode) -> Result<EbuR128, Failure> {
    let channels = pcm.channels.max(1) as u32;
    let mut meter = EbuR128::new(channels, pcm.rate, mode).map_err(failed)?;
    if channels == 1 {
        meter.set_channel(0, Channel::DualMono).map_err(failed)?;
    }
    Ok(meter)
}

pub fn kept_samples<'a>(pcm: &'a Pcm, kept: &'a [Span]) -> impl Iterator<Item = &'a [f32]> {
    let channels = pcm.channels.max(1) as usize;
    let frames = pcm.frames();
    kept.iter().filter_map(move |span| {
        let (start, end) = (span.start.min(frames), span.end.min(frames));
        (start < end).then(|| &pcm.samples[start as usize * channels..end as usize * channels])
    })
}

pub fn measure(pcm: &Pcm, kept: &[Span], control: &Control) -> Result<Option<f64>, Failure> {
    let channels = pcm.channels.max(1) as usize;
    let mut meter = meter(pcm, Mode::I)?;
    for samples in kept_samples(pcm, kept) {
        for block in samples.chunks(BLOCK * channels) {
            control.check()?;
            meter.add_frames_f32(block).map_err(failed)?;
        }
    }
    let loudness = meter.loudness_global().map_err(failed)?;
    Ok(loudness.is_finite().then_some(loudness))
}

pub fn apply(
    pcm: &mut Pcm,
    kept: &[Span],
    target: f64,
    max_gain: f64,
    control: &Control,
) -> Result<(), Failure> {
    match measure(pcm, kept, control)? {
        Some(loudness) => gain::apply(pcm, (target - loudness).min(max_gain), control),
        None => Ok(()),
    }
}
