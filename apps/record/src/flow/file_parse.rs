use std::path::Path;

use serde_yaml_ng::{Mapping, Value};

use super::bands::{BAND, BAND_SHAPE, MAX_BANDS, REQUIRED};
use super::built_in::every_kind;
use super::file::{Content, stem};
use super::file_text::{VERSION, alternatives};
use super::params::{Choice, NARROWEST_HZ, Number};
use super::{Band, Filter, Kind};

const LONGEST_SHOWN: usize = 40;

fn shown(value: &Value) -> String {
    match value {
        Value::Null => "nothing".into(),
        Value::Bool(value) => value.to_string(),
        Value::Number(value) => value.to_string(),
        Value::String(value) if value.chars().count() > LONGEST_SHOWN => {
            let start: String = value.chars().take(LONGEST_SHOWN).collect();
            format!("{:?}", format!("{start}..."))
        }
        Value::String(value) => format!("{value:?}"),
        Value::Sequence(_) => "a list".into(),
        Value::Mapping(_) => "a map".into(),
        Value::Tagged(_) => "a tagged value".into(),
    }
}

fn known_keys(map: &Mapping, what: &str, allowed: &[&str]) -> Result<(), String> {
    let is_known = |key: &Value| key.as_str().is_some_and(|key| allowed.contains(&key));
    match map.keys().find(|key| !is_known(key)) {
        Some(key) => Err(format!(
            "unknown {what} {}; allowed: {}",
            shown(key),
            allowed.join(", ")
        )),
        None => Ok(()),
    }
}

fn read_number<T>(map: &Mapping, number: &Number<T>, target: &mut T) -> Result<(), String> {
    let Some(value) = map.get(number.name) else {
        return Ok(());
    };
    let (low, high) = number.range;
    match value.as_f64() {
        Some(exact) if (low..=high).contains(&exact) => {
            number.set_exactly(target, exact);
            Ok(())
        }
        found => {
            let wanted = if found.is_some() { "" } else { "a number, " };
            Err(format!(
                "{} must be {wanted}{low} to {high}, got {}",
                number.name,
                shown(value)
            ))
        }
    }
}

fn read_choice<T>(map: &Mapping, choice: &Choice<T>, target: &mut T) -> Result<(), String> {
    let Some(value) = map.get(choice.name) else {
        return Ok(());
    };
    let is_value = |wanted: &str| match (value, wanted.parse::<f64>()) {
        (Value::Number(number), Ok(wanted)) => number.as_f64() == Some(wanted),
        (Value::String(text), Err(_)) => text == wanted,
        _ => false,
    };
    let Some(option) = choice.values.iter().position(|wanted| is_value(wanted)) else {
        return Err(format!(
            "{} must be {}, got {}",
            choice.name,
            alternatives(choice.values),
            shown(value)
        ));
    };
    choice.set(target, option);
    Ok(())
}

fn read_band(value: &Value) -> Result<Band, String> {
    let Value::Mapping(map) = value else {
        return Err(format!("a band must be a map, got {}", shown(value)));
    };
    let names = BAND.iter().map(|number| number.name);
    let allowed: Vec<&str> = std::iter::once(BAND_SHAPE.name).chain(names).collect();
    known_keys(map, "parameter", &allowed)?;
    if let Some(name) = REQUIRED.iter().find(|name| !map.contains_key(**name)) {
        return Err(format!("{name} is missing; every band needs it"));
    }
    let mut band = Band::fresh();
    read_choice(map, &BAND_SHAPE, &mut band)?;
    for number in &BAND {
        read_number(map, number, &mut band)?;
    }
    Ok(band)
}

fn read_bands(map: &Mapping) -> Result<Vec<Band>, String> {
    let rule = format!("a list of 1 to {MAX_BANDS} bands");
    match map.get("bands") {
        None => Err(format!("bands is missing; it must be {rule}")),
        Some(Value::Sequence(bands)) if (1..=MAX_BANDS).contains(&bands.len()) => bands
            .iter()
            .enumerate()
            .map(|(i, band)| read_band(band).map_err(|reason| format!("bands[{i}]: {reason}")))
            .collect(),
        Some(Value::Sequence(bands)) => Err(format!("bands must be {rule}, got {}", bands.len())),
        Some(other) => Err(format!("bands must be {rule}, got {}", shown(other))),
    }
}

fn read_parameters(map: &Mapping, mut kind: Kind) -> Result<Filter, String> {
    let mut allowed = vec!["type", "enabled"];
    allowed.extend(kind.numbers().iter().map(|number| number.name));
    allowed.extend(kind.choices().iter().map(|choice| choice.name));
    if matches!(kind, Kind::Eq { .. }) {
        allowed.push("bands");
    }
    known_keys(map, "parameter", &allowed)?;
    let enabled = match map.get("enabled") {
        None => true,
        Some(Value::Bool(enabled)) => *enabled,
        Some(other) => {
            let found = shown(other);
            return Err(format!("enabled must be true or false, got {found}"));
        }
    };
    for number in kind.numbers() {
        read_number(map, number, &mut kind)?;
    }
    for choice in kind.choices() {
        read_choice(map, choice, &mut kind)?;
    }
    match &mut kind {
        Kind::Eq { bands } => *bands = read_bands(map)?,
        Kind::DeEsser { from_hz, to_hz, .. } if *to_hz - *from_hz < NARROWEST_HZ => {
            return Err(format!(
                "to_hz must be at least {NARROWEST_HZ} Hz above from_hz, got {from_hz} to {to_hz}"
            ));
        }
        _ => {}
    }
    Ok(Filter { kind, enabled })
}

fn read_filter(index: usize, value: &Value) -> Result<Filter, String> {
    let place = format!("filters[{index}]");
    let Value::Mapping(map) = value else {
        let found = shown(value);
        return Err(format!("{place} must be a map with a type, got {found}"));
    };
    let kinds = every_kind();
    let allowed = kinds.each_ref().map(Kind::type_name).join(", ");
    let Some(name) = map.get("type") else {
        return Err(format!("{place}: type is missing; allowed: {allowed}"));
    };
    let found = kinds.iter().find(|k| name.as_str() == Some(k.type_name()));
    let Some(kind) = found else {
        let name = shown(name);
        return Err(format!("{place}: unknown type {name}; allowed: {allowed}"));
    };
    read_parameters(map, kind.clone())
        .map_err(|reason| format!("{place} ({}): {reason}", kind.type_name()))
}

fn load(text: &str) -> Result<Value, String> {
    serde_yaml_ng::from_str(text).map_err(|error| {
        let reason = error.to_string();
        match error.location() {
            Some(at) if !reason.contains("line ") => format!("line {}: {reason}", at.line()),
            _ => reason,
        }
    })
}

pub fn name_in(text: &str) -> Option<String> {
    let value = load(text).ok()?;
    let name = value.get("name")?.as_str()?.trim();
    (!name.is_empty()).then(|| name.to_owned())
}

pub fn parse(text: &str, path: &Path) -> Result<Content, String> {
    let value = load(text)?;
    let empty = Mapping::new();
    let map = match &value {
        Value::Mapping(map) => map,
        Value::Null => &empty,
        other => {
            return Err(format!(
                "the file must be a map with version, name and filters, got {}",
                shown(other)
            ));
        }
    };
    match map.get("version") {
        None => return Err(format!("version is missing; it must be {VERSION}")),
        Some(version) if version.as_f64() == Some(VERSION as f64) => {}
        Some(other) => return Err(format!("version must be {VERSION}, got {}", shown(other))),
    }
    known_keys(map, "key", &["version", "name", "filters"])?;
    let name = match map.get("name") {
        None => stem(path),
        Some(Value::String(name)) if name.trim().is_empty() => stem(path),
        Some(Value::String(name)) => name.trim().to_owned(),
        Some(other) => return Err(format!("name must be text, got {}", shown(other))),
    };
    let filters = match map.get("filters") {
        None => return Err("filters is missing; it must be a list".into()),
        Some(Value::Sequence(filters)) => filters
            .iter()
            .enumerate()
            .map(|(index, filter)| read_filter(index, filter))
            .collect::<Result<_, _>>()?,
        Some(other) => return Err(format!("filters must be a list, got {}", shown(other))),
    };
    Ok(Content { name, filters })
}
