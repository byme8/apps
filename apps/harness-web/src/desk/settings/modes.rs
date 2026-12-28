#[cfg(test)]
mod tests;

use crate::harness::{Harness, Mode};
use crate::link::beside::settings::{ModeChoice, ModeRow};

const OWN_SETTINGS: &str = "The mode of its own settings";
const LIMITED: &str = "Not on every model";
const NEVER_ASKS: &str = "Never asks.";

struct About {
    mode: String,
    start: String,
    never_asks: bool,
}

fn asking(harness: &Harness) -> &str {
    let mode = harness.mode(&harness.asking_mode);
    mode.map_or(&harness.asking_mode, |mode| &mode.name)
}

fn what_it_does(mode: &Mode, asking: &str) -> String {
    let does = if mode.never_asks {
        Some(NEVER_ASKS.to_string())
    } else {
        let description = mode.description.as_ref();
        description.map(|description| format!("{description}."))
    };
    let limit = format!("Where it is not offered, a new thread starts in {asking}.");
    let limit = mode.is_limited.then_some(limit);
    let sentences: Vec<String> = does.into_iter().chain(limit).collect();
    sentences.join(" ")
}

fn by_agent(ending: &str) -> String {
    format!(
        "When an agent starts a thread on a model without its own mode, the thread starts in {ending}."
    )
}

fn about(harness: &Harness, chosen: Option<&str>) -> About {
    let asking = asking(harness);
    let name = &harness.name;
    match chosen.map(|chosen| harness.mode(chosen)) {
        None => About {
            mode: format!("New threads start in the mode that {name} itself is set to."),
            start: by_agent(asking),
            never_asks: false,
        },
        Some(None) => About {
            mode: format!(
                "{name} does not offer this mode any more. New threads start in {asking}."
            ),
            start: by_agent(asking),
            never_asks: false,
        },
        Some(Some(mode)) => About {
            mode: what_it_does(mode, asking),
            start: by_agent(if mode.never_asks {
                "this one and never asks"
            } else {
                "this one"
            }),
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
