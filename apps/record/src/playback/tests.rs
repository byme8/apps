use std::sync::Arc;

use super::Shared;
use crate::audio::Pcm;
use crate::playback_voice::Voice;

const RATE: u32 = 1_000;
const FRAMES: u64 = 1_000;

fn audio(sample: impl Fn(u64) -> f32) -> Arc<Pcm> {
    Arc::new(Pcm {
        rate: RATE,
        channels: 1,
        samples: (0..FRAMES).map(sample).collect(),
    })
}

fn ramp() -> Arc<Pcm> {
    audio(|i| i as f32 / FRAMES as f32)
}

fn voice(track: u64, audio: Arc<Pcm>, from: u64, to: u64) -> Voice {
    Voice {
        track,
        audio: Some(audio),
        spans: vec![(from, to)],
        offset: from as i64,
        takeover: None,
    }
}

fn heard(shared: &Shared, frames: usize) -> Vec<f32> {
    let mut out = vec![0.0; frames];
    shared.fill(&mut out, 1);
    out
}

fn playing(audio: Arc<Pcm>, from: f64) -> Shared {
    let shared = Shared::default();
    shared.play(vec![voice(1, audio, 0, FRAMES)], from, 1.0, RATE);
    shared
}

// TEST_POINT: splitting a track while it plays must not be audible, and each half must then follow its own filters (review finding 3).
#[test]
fn dividing_a_voice_is_silent_and_halves_change_alone() {
    let source = ramp();
    let shared = playing(source.clone(), 0.0);
    let split = 500;
    heard(&shared, 400);
    let half = |track, from, to| voice(track, source.clone(), from, to);
    shared.divide(1, [half(1, 0, split), half(2, split, FRAMES)]);
    assert_eq!(heard(&shared, 200), source.samples[400..600]);
    shared.replace(2, audio(|_| -0.5));
    let after = heard(&shared, 100);
    assert_eq!(after[50], -0.5);
    shared.play(
        vec![
            voice(1, source.clone(), 0, split),
            voice(2, source.clone(), split, FRAMES),
        ],
        0.4,
        1.0,
        RATE,
    );
    shared.replace(1, audio(|_| -0.5));
    let across = heard(&shared, 200);
    assert_eq!(across[50], -0.5);
    assert_eq!(across[100..], source.samples[500..600]);
}

// TEST_POINT: Play from a new position must be heard from there, not from where the last run was (review finding 7).
#[test]
fn play_starts_the_next_fill_at_its_position() {
    let source = ramp();
    let shared = playing(source.clone(), 0.0);
    heard(&shared, 100);
    for from in [700u64, 200] {
        let at = from as f64 / RATE as f64;
        shared.play(vec![voice(1, source.clone(), 0, FRAMES)], at, 1.0, RATE);
        assert_eq!(shared.position(), Some(from));
        let range = from as usize..from as usize + 50;
        assert_eq!(heard(&shared, 50), source.samples[range]);
    }
}

// TEST_POINT: flipping Original/Processed mid-play must not click or jump (R4).
#[test]
fn replacing_audio_fades_over_in_place() {
    let shared = playing(audio(|_| 0.2), 0.0);
    let mut out = heard(&shared, 100);
    shared.replace(1, audio(|_| 0.8));
    out.extend(heard(&shared, 100));
    let step = out.windows(2).map(|w| (w[1] - w[0]).abs());
    assert!(step.fold(0.0f32, f32::max) <= 0.6 / 10.0 + 1e-6);
    assert_eq!(out[199], 0.8);
    assert_eq!(shared.position(), Some(200));
}
