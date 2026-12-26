use std::path::PathBuf;

use super::*;
use crate::flow::dynamics::Compressor;
use crate::flow::key::RenderKey;
use crate::flow::{Band, Filter, Kind, Shape, biquad, de_esser, eq, leveler, limiter, loudness};
use crate::project::{Modification, Project, Track};

fn loud(source: &Pcm, kept: &[Span], max_gain: f64) -> Pcm {
    let mut out = source.clone();
    loudness::apply(&mut out, kept, -16.0, max_gain, &Control::default()).unwrap();
    out
}

fn at_lufs(mut pcm: Pcm, target: f64) -> Pcm {
    let gain = factor(target - lufs(&pcm)) as f32;
    pcm.samples.iter_mut().for_each(|s| *s *= gain);
    pcm
}

fn change_db(before: &Pcm, after: &Pcm, from: f64, to: f64) -> f64 {
    rms_db(&part(after, from, to)) - rms_db(&part(before, from, to))
}

// TEST_POINT: Voice has to bring a quiet take to the podcast level, but must not blow up a take beyond the gain the card allows.
#[test]
fn loudness_reaches_the_target_within_its_maximum_gain() {
    let quiet = at_lufs(tone(997.0, -30.0, 3.0), -34.0);
    let out = loud(&quiet, &whole(&quiet), 30.0);
    assert!((lufs(&out) + 16.0).abs() < 0.5, "{}", lufs(&out));
    let capped = loud(&quiet, &whole(&quiet), 6.0);
    assert!((lufs(&capped) + 28.0).abs() < 0.05, "{}", lufs(&capped));
}

// TEST_POINT: a removed bang must not keep the speech quiet, and the halves of a split take must not end up at different levels (R3).
#[test]
fn a_cut_part_does_not_count_and_split_halves_share_the_gain() {
    let speech = at_lufs(tone(300.0, -30.0, 4.0), -34.0);
    let bang = at_lufs(tone(997.0, -10.0, 2.0), -6.0);
    let source = joined(&[&speech, &bang]);
    let cut_from = speech.frames();
    let frames = source.frames();

    let track = Track::new("a".into(), "g".into(), "take.wav".into(), RATE, frames);
    let mut project = Project::new();
    project.add_track(track.clone(), None);
    project.tracks[0].mods.push(Modification::Cut {
        start: cut_from,
        end: frames,
    });
    let mut second = project.tracks[0].clone();
    second.mods.push(Modification::Trim {
        start: 2 * RATE as u64,
        end: frames,
    });
    project.tracks[0].mods.push(Modification::Trim {
        start: 0,
        end: 2 * RATE as u64,
    });
    project.add_track(second, Some(1));

    let filters: Vec<Filter> = vec![
        Kind::Loudness {
            target_lufs: -16.0,
            max_gain_db: 30.0,
        }
        .into(),
    ];
    let keys: Vec<RenderKey> = project
        .tracks
        .iter()
        .map(|t| RenderKey::of(&project, t, &filters).unwrap())
        .collect();
    assert_eq!(keys[0], keys[1]);
    let kept = keys[0].kept.clone().unwrap();
    assert_eq!(kept, project.kept(&PathBuf::from("take.wav")));
    assert_eq!(
        kept,
        [Span {
            start: 0,
            end: cut_from
        }]
    );
    let out = loud(&source, &kept, 30.0);
    let speech_out = part(&out, 0.0, 4.0);
    assert!(
        (lufs(&speech_out) + 16.0).abs() < 0.5,
        "{}",
        lufs(&speech_out)
    );
    let with_bang = loud(&source, &whole(&source), 30.0);
    assert!(lufs(&part(&with_bang, 0.0, 4.0)) < -30.0);
}

// TEST_POINT: the export must not clip between samples, which a sample-peak limiter would let through.
#[test]
fn limiter_holds_the_true_peak_at_its_ceiling() {
    let mut hiss = noise(-8.0);
    let source = pcm(RATE, 1, RATE as usize, |t| {
        let at = (t * RATE as f64).round() as u64;
        let phase = std::f64::consts::FRAC_PI_4;
        1.4 * (std::f64::consts::FRAC_PI_2 * at as f64 + phase).sin() + hiss(t)
    });
    for ceiling in [-1.0, -6.0] {
        let mut out = source.clone();
        limiter::apply(&mut out, ceiling, 50.0, &Control::default()).unwrap();
        let peak = true_peak_db(&out);
        assert!(peak <= ceiling + 0.1, "{peak} over {ceiling}");
        assert!(peak > ceiling - 3.0, "{peak} far under {ceiling}");
    }
}

fn levelled(source: &Pcm) -> Pcm {
    let mut out = source.clone();
    leveler::apply(&mut out, &whole(source), -20.0, 15.0, &Control::default()).unwrap();
    out
}

// TEST_POINT: a take that starts loud and ends soft has to come out even (D17).
#[test]
fn leveler_brings_loud_and_soft_halves_together() {
    let first = at_lufs(tone(300.0, -20.0, 10.0), -12.0);
    let second = at_lufs(tone(300.0, -30.0, 10.0), -32.0);
    let out = levelled(&joined(&[&first, &second]));
    let apart = lufs(&part(&out, 0.0, 10.0)) - lufs(&part(&out, 10.0, 20.0));
    assert!(apart.abs() <= 4.0, "{apart}");
}

// TEST_POINT: the leveler must not pump the room noise of a pause up to the level of speech.
#[test]
fn leveler_does_not_raise_a_pause_above_the_speech_beside_it() {
    let speech = at_lufs(tone(300.0, -25.0, 6.0), -28.0);
    let pause = tone(300.0, -80.0, 6.0);
    let source = joined(&[&speech, &pause, &speech]);
    let out = levelled(&source);
    let spoken = change_db(&source, &out, 1.0, 5.0).max(change_db(&source, &out, 13.0, 17.0));
    for second in 6..12 {
        let paused = change_db(&source, &out, second as f64, second as f64 + 1.0);
        assert!(paused <= spoken + 0.2, "{paused} against {spoken}");
    }
}

// TEST_POINT: the compressor card promises a ratio above a threshold, and must not move the stereo image.
#[test]
fn compressor_reduces_by_the_ratio_and_links_the_channels() {
    let mut source = pcm(RATE, 2, RATE as usize, |t| {
        factor(-10.0) * (std::f64::consts::TAU * 1000.0 * t).sin()
    });
    for frame in source.samples.chunks_mut(2) {
        frame[1] *= 0.25;
    }
    let mut out = source.clone();
    let compressor = Compressor {
        threshold_db: -22.0,
        ratio: 3.0,
        knee_db: 0.0,
        attack_ms: 5.0,
        release_ms: 500.0,
        makeup_db: 0.0,
    };
    compressor.apply(&mut out, &Control::default()).unwrap();
    let change = change_db(&source, &out, 0.5, 1.0);
    assert!((change + 8.0).abs() < 0.5, "{change}");
    for (before, after) in source.samples.chunks(2).zip(out.samples.chunks(2)) {
        if before[0].abs() > 0.01 {
            assert!((after[0] / before[0] - after[1] / before[1]).abs() < 1e-4);
        }
    }
}

fn changed_at(hz: f64, filter: impl Fn(&mut Pcm)) -> f64 {
    let source = tone(hz, -12.0, 1.0);
    let mut out = source.clone();
    filter(&mut out);
    change_db(&source, &out, 0.5, 1.0)
}

// TEST_POINT: each tone-shaping filter must act where its card says and leave the rest of the voice alone.
#[test]
fn eq_high_pass_and_de_esser_act_only_around_their_frequency() {
    let control = Control::default();
    let band = [Band {
        shape: Shape::Peak,
        frequency_hz: 1000.0,
        gain_db: 6.0,
        q: 2.0,
    }];
    let peak = |pcm: &mut Pcm| eq::apply(pcm, &band, &control).unwrap();
    assert!((changed_at(1000.0, peak) - 6.0).abs() < 0.3);
    assert!(changed_at(60.0, peak).abs() < 0.5);
    assert!(changed_at(12_000.0, peak).abs() < 0.5);

    let high = |pcm: &mut Pcm| biquad::high_pass(pcm, 200.0, 12, &control).unwrap();
    assert!(changed_at(40.0, high) < -20.0);
    assert!(changed_at(2000.0, high).abs() < 0.5);

    let de = |pcm: &mut Pcm| {
        de_esser::apply(pcm, 5000.0, 9000.0, -40.0, 6.0, &control).unwrap();
    };
    assert!(changed_at(6700.0, de) < -4.0, "{}", changed_at(6700.0, de));
    assert!(changed_at(300.0, de).abs() < 0.5);
}
