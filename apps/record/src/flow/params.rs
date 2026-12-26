use super::Kind;
pub use super::bands::{BAND, BAND_SHAPE, MAX_BANDS};
use super::units::Unit;

pub const NARROWEST_HZ: f64 = 100.0;
const SLOPES: [u32; 2] = [12, 24];

pub struct Number<T> {
    pub name: &'static str,
    pub label: &'static str,
    pub unit: Unit,
    pub range: (f64, f64),
    pub default: f64,
    pub speed: f64,
    pub(super) read: fn(&T) -> Option<f64>,
    pub(super) write: fn(&mut T, f64),
}

impl<T> Number<T> {
    pub fn get(&self, target: &T) -> Option<f64> {
        (self.read)(target)
    }

    pub fn set(&self, target: &mut T, value: f64) {
        let steps = self.unit.steps_per_one();
        let (low, high) = self.range;
        let value = ((value * steps).round() / steps).clamp(low, high);
        (self.write)(target, value);
    }

    pub fn set_exactly(&self, target: &mut T, value: f64) {
        (self.write)(target, value);
    }
}

pub struct Choice<T> {
    pub name: &'static str,
    pub label: &'static str,
    pub options: &'static [&'static str],
    pub values: &'static [&'static str],
    pub(super) read: fn(&T) -> usize,
    pub(super) write: fn(&mut T, usize),
}

impl<T> Choice<T> {
    pub fn get(&self, target: &T) -> usize {
        (self.read)(target)
    }

    pub fn set(&self, target: &mut T, option: usize) {
        if option < self.options.len() {
            (self.write)(target, option);
        }
    }
}

macro_rules! numbers {
    ($table:ident: $variant:ident {
        $($name:ident $label:literal $unit:ident $low:literal to $high:literal,
            default $default:literal, speed $speed:literal;)+
    }) => {
        static $table: &[Number<Kind>] = &[$(Number {
            name: stringify!($name),
            label: $label,
            unit: Unit::$unit,
            range: ($low, $high),
            default: $default,
            speed: $speed,
            read: |kind| match kind {
                Kind::$variant { $name, .. } => Some(*$name),
                _ => None,
            },
            write: |kind, value| {
                if let Kind::$variant { $name, .. } = kind {
                    *$name = value;
                }
            },
        }),+];
    };
}

numbers! { HIGH_PASS: HighPass {
    frequency_hz "Frequency" Hertz 20.0 to 1000.0, default 80.0, speed 1.0;
} }

numbers! { DENOISE: Denoise {
    max_reduction_db "Most reduction" Decibels 0.0 to 60.0, default 12.0, speed 0.1;
} }

numbers! { DE_ESSER: DeEsser {
    from_hz "From" Hertz 2000.0 to 12000.0, default 5000.0, speed 10.0;
    to_hz "To" Hertz 3000.0 to 16000.0, default 9000.0, speed 10.0;
    threshold_db "Threshold" Decibels -60.0 to 0.0, default -30.0, speed 0.1;
    max_reduction_db "Most reduction" Decibels 0.0 to 24.0, default 6.0, speed 0.1;
} }

numbers! { COMPRESSOR: Compressor {
    threshold_db "Threshold" Decibels -60.0 to 0.0, default -22.0, speed 0.1;
    ratio "Ratio" Ratio 1.0 to 20.0, default 3.0, speed 0.05;
    knee_db "Knee" Decibels 0.0 to 24.0, default 6.0, speed 0.1;
    attack_ms "Attack" Milliseconds 0.1 to 200.0, default 10.0, speed 0.1;
    release_ms "Release" Milliseconds 5.0 to 2000.0, default 120.0, speed 1.0;
    makeup_db "Make-up gain" Decibels 0.0 to 24.0, default 0.0, speed 0.1;
} }

numbers! { LOUDNESS: Loudness {
    target_lufs "Target" Lufs -40.0 to -5.0, default -16.0, speed 0.1;
    max_gain_db "Most gain" Decibels 0.0 to 40.0, default 30.0, speed 0.1;
} }

numbers! { LEVELER: Leveler {
    target_lufs "Target" Lufs -40.0 to -5.0, default -20.0, speed 0.1;
    range_db "Range" Decibels 0.0 to 30.0, default 15.0, speed 0.1;
} }

numbers! { LIMITER: Limiter {
    ceiling_dbtp "Ceiling" TruePeak -12.0 to 0.0, default -1.0, speed 0.1;
    release_ms "Release" Milliseconds 5.0 to 1000.0, default 50.0, speed 1.0;
} }

numbers! { GAIN: Gain {
    gain_db "Gain" Decibels -40.0 to 40.0, default 0.0, speed 0.1;
} }

static SLOPE: [Choice<Kind>; 1] = [Choice {
    name: "slope_db_per_octave",
    label: "Slope per octave",
    options: &["12 dB", "24 dB"],
    values: &["12", "24"],
    read: |kind| match kind {
        Kind::HighPass {
            slope_db_per_octave,
            ..
        } => SLOPES
            .iter()
            .position(|s| s == slope_db_per_octave)
            .unwrap_or(0),
        _ => 0,
    },
    write: |kind, option| {
        if let Kind::HighPass {
            slope_db_per_octave,
            ..
        } = kind
        {
            *slope_db_per_octave = SLOPES[option];
        }
    },
}];

impl Kind {
    pub fn numbers(&self) -> &'static [Number<Kind>] {
        match self {
            Kind::HighPass { .. } => HIGH_PASS,
            Kind::Denoise { .. } => DENOISE,
            Kind::Loudness { .. } => LOUDNESS,
            Kind::Leveler { .. } => LEVELER,
            Kind::Eq { .. } => &[],
            Kind::DeEsser { .. } => DE_ESSER,
            Kind::Compressor { .. } => COMPRESSOR,
            Kind::Gain { .. } => GAIN,
            Kind::Limiter { .. } => LIMITER,
        }
    }

    pub fn choices(&self) -> &'static [Choice<Kind>] {
        match self {
            Kind::HighPass { .. } => &SLOPE,
            _ => &[],
        }
    }

    pub fn set(&mut self, number: &Number<Kind>, value: f64) {
        let value = match (&*self, number.name) {
            (Kind::DeEsser { to_hz, .. }, "from_hz") => value.min((to_hz - NARROWEST_HZ).floor()),
            (Kind::DeEsser { from_hz, .. }, "to_hz") => value.max((from_hz + NARROWEST_HZ).ceil()),
            _ => value,
        };
        number.set(self, value);
    }

    pub fn with_defaults(mut self) -> Self {
        for number in self.numbers() {
            number.set(&mut self, number.default);
        }
        self
    }
}
