pub mod bands;
pub mod biquad;
pub mod built_in;
pub mod de_esser;
pub mod denoise;
pub mod dynamics;
pub mod eq;
pub mod file;
mod file_parse;
mod file_text;
pub mod gain;
pub mod key;
pub mod leveler;
pub mod limiter;
mod link;
pub mod loudness;
pub mod params;
pub mod render;
#[cfg(test)]
mod tests;
pub mod units;

use serde::{Deserialize, Serialize};

pub use built_in::voice;
pub use link::{Changes, Flow, Link};

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Shape {
    Peak,
    LowShelf,
    HighShelf,
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Band {
    pub shape: Shape,
    pub frequency_hz: f64,
    pub gain_db: f64,
    pub q: f64,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum Kind {
    HighPass {
        frequency_hz: f64,
        slope_db_per_octave: u32,
    },
    Denoise {
        max_reduction_db: f64,
    },
    Loudness {
        target_lufs: f64,
        max_gain_db: f64,
    },
    Leveler {
        target_lufs: f64,
        range_db: f64,
    },
    Eq {
        bands: Vec<Band>,
    },
    DeEsser {
        from_hz: f64,
        to_hz: f64,
        threshold_db: f64,
        max_reduction_db: f64,
    },
    Compressor {
        threshold_db: f64,
        ratio: f64,
        knee_db: f64,
        attack_ms: f64,
        release_ms: f64,
        makeup_db: f64,
    },
    Gain {
        gain_db: f64,
    },
    Limiter {
        ceiling_dbtp: f64,
        release_ms: f64,
    },
}

impl Kind {
    pub fn name(&self) -> &'static str {
        match self {
            Kind::HighPass { .. } => "High-pass",
            Kind::Denoise { .. } => "Noise reduction",
            Kind::Loudness { .. } => "Loudness",
            Kind::Leveler { .. } => "Leveler",
            Kind::Eq { .. } => "EQ",
            Kind::DeEsser { .. } => "De-esser",
            Kind::Compressor { .. } => "Compressor",
            Kind::Gain { .. } => "Gain",
            Kind::Limiter { .. } => "Limiter",
        }
    }

    pub fn summary(&self) -> String {
        match self {
            Kind::HighPass { frequency_hz, .. } => units::hertz(*frequency_hz),
            Kind::Denoise { max_reduction_db }
            | Kind::DeEsser {
                max_reduction_db, ..
            } => units::decibels(*max_reduction_db),
            Kind::Loudness { target_lufs, .. } | Kind::Leveler { target_lufs, .. } => {
                units::lufs(*target_lufs)
            }
            Kind::Eq { bands } if bands.len() == 1 => "1 band".into(),
            Kind::Eq { bands } => format!("{} bands", bands.len()),
            Kind::Compressor { ratio, .. } => units::ratio(*ratio),
            Kind::Gain { gain_db } => units::decibels(*gain_db),
            Kind::Limiter { ceiling_dbtp, .. } => units::true_peak(*ceiling_dbtp),
        }
    }
}

fn enabled() -> bool {
    true
}

fn is_true(value: &bool) -> bool {
    *value
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Filter {
    #[serde(flatten)]
    pub kind: Kind,
    #[serde(default = "enabled", skip_serializing_if = "is_true")]
    pub enabled: bool,
}

impl From<Kind> for Filter {
    fn from(kind: Kind) -> Self {
        Self {
            kind,
            enabled: true,
        }
    }
}
