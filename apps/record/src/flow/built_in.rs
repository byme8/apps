use super::{Band, Filter, Kind, Shape};

pub fn voice() -> Vec<Filter> {
    let bands = vec![
        Band {
            shape: Shape::Peak,
            frequency_hz: 250.0,
            gain_db: -3.0,
            q: 1.0,
        },
        Band {
            shape: Shape::HighShelf,
            frequency_hz: 4000.0,
            gain_db: 2.0,
            q: 0.7,
        },
    ];
    [
        Kind::HighPass {
            frequency_hz: 80.0,
            slope_db_per_octave: 12,
        },
        Kind::Denoise {
            max_reduction_db: 12.0,
        },
        Kind::Loudness {
            target_lufs: -20.0,
            max_gain_db: 30.0,
        },
        Kind::Leveler {
            target_lufs: -20.0,
            range_db: 15.0,
        },
        Kind::Eq { bands },
        Kind::DeEsser {
            from_hz: 5000.0,
            to_hz: 9000.0,
            threshold_db: -30.0,
            max_reduction_db: 6.0,
        },
        Kind::Compressor {
            threshold_db: -22.0,
            ratio: 3.0,
            knee_db: 6.0,
            attack_ms: 10.0,
            release_ms: 120.0,
            makeup_db: 0.0,
        },
        Kind::Loudness {
            target_lufs: -16.0,
            max_gain_db: 12.0,
        },
        Kind::Limiter {
            ceiling_dbtp: -1.0,
            release_ms: 50.0,
        },
    ]
    .into_iter()
    .map(Filter::from)
    .collect()
}

pub fn every_kind() -> [Kind; 9] {
    [
        Kind::HighPass {
            frequency_hz: 0.0,
            slope_db_per_octave: 12,
        },
        Kind::Denoise {
            max_reduction_db: 0.0,
        },
        Kind::Eq {
            bands: vec![Band::fresh()],
        },
        Kind::DeEsser {
            from_hz: 0.0,
            to_hz: 0.0,
            threshold_db: 0.0,
            max_reduction_db: 0.0,
        },
        Kind::Compressor {
            threshold_db: 0.0,
            ratio: 0.0,
            knee_db: 0.0,
            attack_ms: 0.0,
            release_ms: 0.0,
            makeup_db: 0.0,
        },
        Kind::Loudness {
            target_lufs: 0.0,
            max_gain_db: 0.0,
        },
        Kind::Leveler {
            target_lufs: 0.0,
            range_db: 0.0,
        },
        Kind::Limiter {
            ceiling_dbtp: 0.0,
            release_ms: 0.0,
        },
        Kind::Gain { gain_db: 0.0 },
    ]
    .map(Kind::with_defaults)
}
