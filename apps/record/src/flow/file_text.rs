use std::fmt::Display;

use super::bands::{BAND, BAND_SHAPE, MAX_BANDS, REQUIRED};
use super::built_in::every_kind;
use super::params::{NARROWEST_HZ, Number};
use super::{Band, Filter, Kind};

pub const VERSION: u64 = 1;

const INTRODUCTION: &str = "\
# A flow for Record: filters that are applied to a recording.
# Record reads this file again when it changes; what is wrong is shown on the track.
#
# version: required, always 1.
# name: how Record lists the flow; without it, the name of the file.
# filters: required, a list. The filters run from top to bottom, and a type may
#   be used more than once. An empty list ([]) leaves the recording as it is.
#
# Every filter needs a type. \"enabled: false\" switches a filter off. A missing
# parameter takes its default. An unknown parameter or a value outside its range
# is an error.
#
# Filter types and their parameters:
";

impl Kind {
    pub fn type_name(&self) -> &'static str {
        match self {
            Kind::HighPass { .. } => "high_pass",
            Kind::Denoise { .. } => "denoise",
            Kind::Loudness { .. } => "loudness",
            Kind::Leveler { .. } => "leveler",
            Kind::Eq { .. } => "eq",
            Kind::DeEsser { .. } => "de_esser",
            Kind::Compressor { .. } => "compressor",
            Kind::Gain { .. } => "gain",
            Kind::Limiter { .. } => "limiter",
        }
    }

    fn purpose(&self) -> &'static str {
        match self {
            Kind::HighPass { .. } => "removes rumble below a frequency",
            Kind::Denoise { .. } => "removes background noise from speech",
            Kind::Loudness { .. } => "one gain for the whole recording, to reach a loudness",
            Kind::Leveler { .. } => {
                "a slow gain that evens out soft and loud speech; range is the most it changes"
            }
            Kind::Eq { .. } => "raises or lowers parts of the spectrum",
            Kind::DeEsser { .. } => "softens sharp s sounds between two frequencies",
            Kind::Compressor { .. } => "lowers what is louder than the threshold",
            Kind::Gain { .. } => "a fixed change of level",
            Kind::Limiter { .. } => "keeps peaks below a ceiling; usually the last filter",
        }
    }
}

pub fn alternatives(values: &[&str]) -> String {
    match values {
        [rest @ .., last] if !rest.is_empty() => format!("{} or {last}", rest.join(", ")),
        _ => values.join(", "),
    }
}

fn line(out: &mut String, indent: usize, name: &str, about: impl Display) {
    out.push_str(&format!("#{:indent$}{name}: {about}\n", ""));
}

fn range<T>(number: &Number<T>) -> String {
    let (low, high) = number.range;
    format!("{low} to {high}{}", number.unit.word())
}

fn describe(out: &mut String, kind: &Kind) {
    line(out, 1, kind.type_name(), kind.purpose());
    for number in kind.numbers() {
        let apart = match (kind, number.name) {
            (Kind::DeEsser { .. }, "to_hz") => {
                format!(", always at least {NARROWEST_HZ} Hz above from_hz")
            }
            _ => String::new(),
        };
        let about = format!("{}, default {}{apart}", range(number), number.default);
        line(out, 3, number.name, about);
    }
    for choice in kind.choices() {
        let default = choice.values[choice.get(kind)];
        let about = format!("{}, default {default}", alternatives(choice.values));
        line(out, 3, choice.name, about);
    }
    if matches!(kind, Kind::Eq { .. }) {
        let about = format!("required, a list of 1 to {MAX_BANDS} bands; each band has");
        line(out, 3, "bands", about);
        let shapes = alternatives(BAND_SHAPE.values);
        line(out, 5, BAND_SHAPE.name, format!("required, {shapes}"));
        for number in &BAND {
            let about = if REQUIRED.contains(&number.name) {
                format!("required, {}", range(number))
            } else {
                format!("{}, default {}", range(number), number.default)
            };
            line(out, 5, number.name, about);
        }
    }
}

fn plain(value: f64) -> f64 {
    value + 0.0
}

fn scalar(name: &str) -> String {
    let quoted = || serde_json::Value::from(name).to_string();
    match serde_yaml_ng::to_string(name) {
        Ok(text) if text.trim_end().lines().count() == 1 => text.trim_end().to_owned(),
        _ => quoted(),
    }
}

fn band_text(band: &Band) -> String {
    let shape = BAND_SHAPE.values[BAND_SHAPE.get(band)];
    let mut text = format!("{}: {shape}", BAND_SHAPE.name);
    for number in &BAND {
        if let Some(value) = number.get(band) {
            text.push_str(&format!(", {}: {}", number.name, plain(value)));
        }
    }
    format!("      - {{ {text} }}\n")
}

fn filter_text(out: &mut String, Filter { kind, enabled }: &Filter) {
    out.push_str(&format!("  - type: {}\n", kind.type_name()));
    if !enabled {
        out.push_str("    enabled: false\n");
    }
    for number in kind.numbers() {
        if let Some(value) = number.get(kind) {
            out.push_str(&format!("    {}: {}\n", number.name, plain(value)));
        }
    }
    for choice in kind.choices() {
        let value = choice.values[choice.get(kind)];
        out.push_str(&format!("    {}: {value}\n", choice.name));
    }
    if let Kind::Eq { bands } = kind {
        out.push_str("    bands:\n");
        out.extend(bands.iter().map(band_text));
    }
}

pub fn text(name: &str, filters: &[Filter]) -> String {
    let mut out = String::from(INTRODUCTION);
    for kind in every_kind() {
        out.push_str("#\n");
        describe(&mut out, &kind);
    }
    out.push_str(&format!("\nversion: {VERSION}\nname: {}\n", scalar(name)));
    if filters.is_empty() {
        out.push_str("filters: []\n");
        return out;
    }
    out.push_str("filters:\n");
    for filter in filters {
        filter_text(&mut out, filter);
    }
    out
}
