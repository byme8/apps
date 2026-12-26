use std::f64::consts::TAU;
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::sync::Arc;

use super::*;
use crate::flow::denoise::{clean, mix};
use crate::flow::render::{Failure, render};
use crate::flow::voice;

fn whole_voice(source: &Pcm) -> Pcm {
    let control = Control::default();
    let filters = voice();
    let dry = render(source, &filters[..1], &whole(source), &[], &control).unwrap();
    let wet = Arc::new(clean(dry, &control).unwrap());
    render(source, &filters, &whole(source), &[wet], &control).unwrap()
}

// TEST_POINT: "at most 12 dB" on the card means noise alone drops by exactly that much, not by whatever the model likes.
#[test]
fn denoise_lowers_noise_by_its_limit() {
    let source = pcm(RATE, 1, 3 * RATE as usize, noise(-30.0));
    let control = Control::default();
    let wet = clean(source.clone(), &control).unwrap();
    let mut out = source.clone();
    mix(&mut out, &wet, 12.0, &control).unwrap();
    let change = rms_db(&part(&out, 0.5, 3.0)) - rms_db(&part(&source, 0.5, 3.0));
    assert!((change + 12.0).abs() < 1.0, "{change}");
}

fn loudest_frame(pcm: &Pcm) -> usize {
    let channels = pcm.channels as usize;
    let loudest = pcm
        .samples
        .iter()
        .enumerate()
        .max_by(|a, b| a.1.abs().total_cmp(&b.1.abs()));
    loudest.unwrap().0 / channels
}

// TEST_POINT: processed audio must stay in step with the source, or cuts and other tracks drift.
#[test]
fn voice_keeps_frames_and_timing() {
    for (rate, channels) in [(48_000, 1u16), (44_100, 2)] {
        let at = rate as usize;
        let mut source = pcm(rate, channels, 2 * rate as usize, |_| 0.0);
        for offset in 0..8 {
            for channel in 0..channels as usize {
                let sign = if offset % 2 == 0 { 0.8 } else { -0.4 };
                source.samples[(at + offset) * channels as usize + channel] = sign;
            }
        }
        let out = whole_voice(&source);
        assert_eq!(out.frames(), source.frames());
        let moved = loudest_frame(&out).abs_diff(loudest_frame(&source));
        assert!(
            moved <= rate as usize / 1000,
            "{rate}: moved {moved} frames"
        );
    }
}

// TEST_POINT: a telephone-rate import sits below several of Voice's frequencies, where a biquad can run away.
#[test]
fn voice_stays_finite_at_eight_kilohertz() {
    let source = pcm(8_000, 1, 16_000, |t| 0.2 * (TAU * 300.0 * t).sin());
    let out = whole_voice(&source);
    assert_eq!(out.samples.len(), source.samples.len());
    assert!(out.samples.iter().all(|s| s.is_finite() && s.abs() <= 1.0));
}

// TEST_POINT: a muted microphone or a take stopped at once has nothing to measure and must still render.
#[test]
fn voice_survives_silence_and_tiny_takes() {
    for frames in [2 * RATE as usize, RATE as usize / 20, 0] {
        let source = pcm(RATE, 1, frames, |_| 0.0);
        let out = whole_voice(&source);
        assert_eq!(out.frames(), frames as u64);
        assert!(out.samples.iter().all(|s| s.is_finite()), "{frames}");
    }
}

// TEST_POINT: an imported surround file must get a result or a reason, never take the app down.
#[test]
fn denoise_on_six_channels_does_not_panic() {
    let source = pcm(RATE, 6, RATE as usize / 2, noise(-30.0));
    let length = source.samples.len();
    let result = catch_unwind(AssertUnwindSafe(|| clean(source, &Control::default())));
    match result {
        Ok(Ok(out)) => {
            println!("six channels: works");
            assert_eq!(out.samples.len(), length);
            assert!(out.samples.iter().all(|s| s.is_finite()));
        }
        Ok(Err(Failure::Failed(reason))) => {
            println!("six channels: fails: {reason}");
            assert!(!reason.is_empty());
        }
        Ok(Err(Failure::Cancelled)) => panic!("cancelled without being asked"),
        Err(_) => panic!("denoise panicked on six channels"),
    }
}
