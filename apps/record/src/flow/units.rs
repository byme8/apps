#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Unit {
    Hertz,
    Decibels,
    TruePeak,
    Lufs,
    Milliseconds,
    Ratio,
    Quality,
}

impl Unit {
    pub fn steps_per_one(self) -> f64 {
        match self {
            Unit::Hertz => 1.0,
            Unit::Decibels | Unit::TruePeak | Unit::Lufs | Unit::Milliseconds => 10.0,
            Unit::Ratio | Unit::Quality => 100.0,
        }
    }

    pub fn word(self) -> &'static str {
        match self {
            Unit::Hertz => " Hz",
            Unit::Decibels => " dB",
            Unit::TruePeak => " dBTP",
            Unit::Lufs => " LUFS",
            Unit::Milliseconds => " ms",
            Unit::Ratio => " (3 is 3:1)",
            Unit::Quality => "",
        }
    }

    pub fn format(self) -> fn(f64) -> String {
        match self {
            Unit::Hertz => hertz,
            Unit::Decibels => decibels,
            Unit::TruePeak => true_peak,
            Unit::Lufs => lufs,
            Unit::Milliseconds => milliseconds,
            Unit::Ratio => ratio,
            Unit::Quality => quality,
        }
    }

    pub fn parse(self) -> fn(&str) -> Option<f64> {
        match self {
            Unit::Hertz => parse_hertz,
            Unit::Decibels => parse_decibels,
            Unit::TruePeak => parse_true_peak,
            Unit::Lufs => parse_lufs,
            Unit::Milliseconds => parse_milliseconds,
            Unit::Ratio => parse_ratio,
            Unit::Quality => parse_quality,
        }
    }
}

fn plain(value: f64) -> f64 {
    (value * 100.0).round() / 100.0 + 0.0
}

pub fn hertz(value: f64) -> String {
    format!("{} Hz", plain(value))
}

pub fn decibels(value: f64) -> String {
    format!("{} dB", plain(value))
}

pub fn true_peak(value: f64) -> String {
    format!("{} dBTP", plain(value))
}

pub fn lufs(value: f64) -> String {
    format!("{} LUFS", plain(value))
}

fn milliseconds(value: f64) -> String {
    format!("{} ms", plain(value))
}

pub fn ratio(value: f64) -> String {
    format!("{}:1", plain(value))
}

fn quality(value: f64) -> String {
    format!("Q {}", plain(value))
}

fn finite(number: &str) -> Option<f64> {
    number.trim().parse().ok().filter(|v: &f64| v.is_finite())
}

fn without_unit(input: &str, unit: &str) -> Option<f64> {
    let input = input.trim().to_lowercase();
    finite(input.strip_suffix(unit).unwrap_or(&input))
}

fn parse_hertz(input: &str) -> Option<f64> {
    let input = input.trim().to_lowercase();
    let number = input.strip_suffix("hz").unwrap_or(&input).trim();
    match number.strip_suffix('k') {
        Some(thousands) => finite(thousands).map(|v| v * 1000.0),
        None => finite(number),
    }
}

fn parse_decibels(input: &str) -> Option<f64> {
    without_unit(input, "db")
}

fn parse_true_peak(input: &str) -> Option<f64> {
    without_unit(input, "dbtp").or_else(|| parse_decibels(input))
}

fn parse_lufs(input: &str) -> Option<f64> {
    without_unit(input, "lufs")
}

fn parse_milliseconds(input: &str) -> Option<f64> {
    without_unit(input, "ms")
}

fn parse_ratio(input: &str) -> Option<f64> {
    without_unit(input, ":1")
}

fn parse_quality(input: &str) -> Option<f64> {
    let input = input.trim().to_lowercase();
    finite(input.strip_prefix('q').unwrap_or(&input))
}
