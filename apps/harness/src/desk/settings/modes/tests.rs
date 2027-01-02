use std::path::PathBuf;

use super::row;
use crate::harness::level::Level;
use crate::harness::{Harness, HarnessState, Mode};

fn mode(value: &str, description: Option<&str>) -> Mode {
    Mode {
        value: value.to_lowercase(),
        name: value.to_string(),
        level: Level::Asks,
        description: description.map(str::to_string),
        is_limited: false,
        never_asks: false,
    }
}

fn harness() -> Harness {
    let auto = Mode {
        is_limited: true,
        level: Level::Reviewed,
        ..mode("Auto", Some("Decides by itself"))
    };
    let bypass = Mode {
        never_asks: true,
        level: Level::Free,
        ..mode("Bypass", Some("Accepts all"))
    };
    Harness {
        id: "fake".to_string(),
        name: "Fake agent".to_string(),
        colour: String::new(),
        icon: None,
        install_command: String::new(),
        sign_in_command: String::new(),
        min_version: String::new(),
        steering: false,
        images: false,
        harness_tools: true,
        forking: true,
        small_room: None,
        modes: vec![mode("Manual", None), auto, bypass],
        state: HarnessState::Ready {
            path: PathBuf::new(),
            version: String::new(),
        },
    }
}

fn told(chosen: Option<&str>) -> (String, String, String, bool) {
    let row = row(&harness(), chosen);
    let by_agent = row.by_agent.strip_prefix(
        "When an agent other than Fake agent starts a thread here and names no mode, the thread starts in ",
    );
    let by_agent = by_agent.unwrap_or(&row.by_agent).to_string();
    (row.value, row.about, by_agent, row.never_asks)
}

fn is_told(chosen: Option<&str>, words: [&str; 3], never_asks: bool) {
    let [value, about, by_agent] = words.map(str::to_string);
    assert_eq!(told(chosen), (value, about, by_agent, never_asks));
}

#[test]
fn without_a_choice_the_agent_itself_decides() {
    is_told(
        None,
        [
            "Set by Fake agent",
            "New threads start in the mode that Fake agent itself is set to.",
            "An agent other than Fake agent has to name a mode when it starts a thread here.",
        ],
        false,
    );
}

#[test]
fn a_chosen_mode_says_what_it_does_and_where_it_is_missing() {
    is_told(Some("manual"), ["Manual", "", "this one."], false);
    is_told(
        Some("auto"),
        [
            "Auto",
            "Decides by itself. Where it is not offered, a new thread starts in the next stricter mode.",
            "this one.",
        ],
        false,
    );
    is_told(
        Some("bypass"),
        ["Bypass", "Never asks.", "this one and never asks."],
        true,
    );
}

#[test]
fn a_mode_that_is_gone_is_shown_by_its_value() {
    is_told(
        Some("old"),
        [
            "old",
            "Fake agent does not offer this mode any more. New threads start in Manual.",
            "An agent other than Fake agent has to name a mode when it starts a thread here.",
        ],
        false,
    );
}

#[test]
fn the_choices_begin_with_the_agents_own_mode() {
    let choices = row(&harness(), None).choices.into_iter();
    let choices: Vec<_> = choices
        .map(|choice| (choice.mode, choice.name, choice.tooltip))
        .collect();
    let of = |mode: Option<&str>, name: &str, tooltip: Option<&str>| {
        let [mode, tooltip] = [mode, tooltip].map(|text| text.map(str::to_string));
        (mode, name.to_string(), tooltip)
    };
    assert_eq!(
        choices,
        [
            of(
                None,
                "Set by Fake agent",
                Some("The mode of its own settings")
            ),
            of(Some("manual"), "Manual", None),
            of(
                Some("auto"),
                "Auto",
                Some("Decides by itself\nNot on every model")
            ),
            of(Some("bypass"), "Bypass", Some("Accepts all")),
        ]
    );
}
