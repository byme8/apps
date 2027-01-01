#[cfg(test)]
mod tests;

use crate::harness::level::{Level, as_strict};
use crate::harness::{Harness, Mode};
use crate::link::beside::settings::{ModeChoice, ModeRow};

const OWN_SETTINGS: &str = "The mode of its own settings";
const LIMITED: &str = "Not on every model";
const WHERE_MISSING: &str =
    "Where it is not offered, a new thread starts in the next stricter mode.";
const NEVER_ASKS: &str = "Never asks.";

struct About {
    mode: String,
    start: String,
    never_asks: bool,
}

fn without_it(harness: &Harness) -> String {
    let name = &harness.name;
    match as_strict(harness.modes.iter(), Level::UNKNOWN) {
        Some(asking) => format!(
            "{name} does not offer this mode any more. New threads start in {}.",
            asking.name
        ),
        None => format!(
            "{name} does not offer this mode any more. A new thread asks you to pick a mode."
        ),
    }
}

fn what_it_does(mode: &Mode) -> String {
    let does = if mode.never_asks {
        Some(NEVER_ASKS.to_string())
    } else {
        let description = mode.description.as_ref();
        description.map(|description| format!("{description}."))
    };
    let limit = mode.is_limited.then(|| WHERE_MISSING.to_string());
    let sentences: Vec<String> = does.into_iter().chain(limit).collect();
    sentences.join(" ")
}

fn has_to_name(name: &str) -> String {
    format!("An agent other than {name} has to name a mode when it starts a thread here.")
}

fn starts_in(name: &str, ending: &str) -> String {
    format!(
        "When an agent other than {name} starts a thread here and names no mode, the thread starts in {ending}."
    )
}

fn about(harness: &Harness, chosen: Option<&str>) -> About {
    let name = &harness.name;
    match chosen.map(|chosen| harness.mode(chosen)) {
        None => About {
            mode: format!("New threads start in the mode that {name} itself is set to."),
            start: has_to_name(name),
            never_asks: false,
        },
        Some(None) => About {
            mode: without_it(harness),
            start: has_to_name(name),
            never_asks: false,
        },
        Some(Some(mode)) => About {
            mode: what_it_does(mode),
            start: starts_in(
                name,
                if mode.never_asks {
                    "this one and never asks"
                } else {
                    "this one"
                },
            ),
            never_asks: mode.never_asks,
        },
    }
}

fn tooltip(mode: &Mode) -> Option<String> {
    let limited = mode.is_limited.then(|| LIMITED.to_string());
    let description = mode.description.clone().into_iter();
    let lines: Vec<String> = description.chain(limited).collect();
    (!lines.is_empty()).then(|| lines.join("\n"))
}

pub fn row(harness: &Harness, chosen: Option<&str>) -> ModeRow {
    let set_by = format!("Set by {}", harness.name);
    let value = chosen.map_or(set_by.as_str(), |chosen| {
        let mode = harness.mode(chosen);
        mode.map_or(chosen, |mode| &mode.name)
    });
    let About {
        mode,
        start,
        never_asks,
    } = about(harness, chosen);
    let own = ModeChoice {
        mode: None,
        name: set_by.clone(),
        tooltip: Some(OWN_SETTINGS.to_string()),
    };
    let offered = harness.modes.iter().map(|mode| ModeChoice {
        mode: Some(mode.value.clone()),
        name: mode.name.clone(),
        tooltip: tooltip(mode),
    });
    ModeRow {
        harness: harness.id.clone(),
        name: harness.name.clone(),
        value: value.to_string(),
        chosen: chosen.map(str::to_string),
        about: mode,
        by_agent: start,
        never_asks,
        choices: std::iter::once(own).chain(offered).collect(),
    }
}
