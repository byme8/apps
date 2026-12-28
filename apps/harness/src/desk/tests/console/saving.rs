use serde_json::json;

use super::AtConsole;
use crate::link::beside::console::ConsoleAct;
use crate::server::command::Command;
use crate::server::event::{Event, Failure};
use crate::server::manual::ManualEvent;

impl AtConsole {
    fn saves(&mut self, name: &str, about: &str) {
        self.sent();
        self.does(ConsoleAct::Save {
            thread: 1,
            form: 9,
            name: name.to_string(),
            about: about.to_string(),
        });
    }

    fn knows(&mut self, tell: fn(Vec<crate::server::manual::ScenarioInfo>) -> ManualEvent) {
        let known = json!([{ "name": "mine", "about": "A turn", "group": "saved" }]);
        let known = serde_json::from_value(known).expect("scenarios");
        self.tells(tell(known));
    }
}

#[test]
fn a_scenario_needs_a_name_of_its_own_and_a_description() {
    let mut at = AtConsole::live(&json!({ "canSave": true }));
    at.knows(ManualEvent::Scenarios);
    for (name, about, problem) in [
        (" ", "A turn", "Give the scenario a name."),
        ("my turn", "A turn", "Use letters, digits and dashes only."),
        (
            "mine",
            "A turn",
            "A scenario with this name already exists.",
        ),
        ("my-turn", " ", "Say in a few words what it shows."),
    ] {
        at.saves(name, about);
        assert_eq!(at.used(9).as_deref(), Some(problem));
    }
    assert!(at.room.to_agents().is_empty());
}

#[test]
fn a_saved_scenario_is_listed_and_shuts_its_form() {
    let mut at = AtConsole::live(&json!({ "canSave": true }));
    at.saves(" mine ", " A turn ");
    let commands = at.room.to_agents();
    let [Command::SaveScenario { name, about, .. }] = &commands[..] else {
        panic!("{commands:?}");
    };
    assert_eq!((name.as_str(), about.as_str()), ("mine", "A turn"));
    assert!(at.sent().is_empty());

    at.knows(ManualEvent::Saved);
    let console = at.room.desk.console_shown();
    assert_eq!(console.scenarios[0].name, "mine");
    assert_eq!(at.used(9), None);
    let line = "Saved as mine. It is listed under Saved.";
    assert_eq!(at.lines().last().map(String::as_str), Some(line));
}

#[test]
fn a_refused_save_says_why_and_a_lost_server_too() {
    let mut at = AtConsole::live(&json!({ "canSave": true }));
    at.saves("mine", "A turn");
    at.tells(ManualEvent::SaveRefused("The disk is full.".to_string()));
    assert_eq!(at.used(9).as_deref(), Some("The disk is full."));

    at.saves("mine", "A turn");
    let reason = Failure {
        message: "Ended".to_string(),
        stderr: String::new(),
    };
    at.room.desk.route(Event::Closed { reason });
    at.shows();
    assert_eq!(at.used(9).as_deref(), Some("The server has exited."));
    assert_eq!(
        at.shows().line,
        "The server has exited. Press Retry in Harness."
    );
}
