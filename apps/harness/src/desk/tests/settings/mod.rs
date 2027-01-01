mod appearance;
mod default_mode;

use serde_json::{Value, json};

use super::{MAIN, Room};
use crate::desk::WindowName;
use crate::harness::NEW_FOLDER;
use crate::link::beside::settings::{Program, Settings, SettingsAct};
use crate::link::intent::Intent;
use crate::server::command::Command;
use crate::server::event::{Event, Failure};
use crate::server::runtime::Survey;

const SETTINGS: WindowName = WindowName::Settings;

pub(super) fn agent(id: &str, state: &Value) -> Value {
    json!({
        "id": id, "name": "Fake agent", "colour": "#4f39f6",
        "installCommand": "get fake", "signInCommand": "",
        "minVersion": "2.0.0", "steering": true, "images": true,
        "modes": [
            { "value": "ask", "name": "Manual", "level": "asks" },
            { "value": "plan", "name": "Plan", "level": "plan", "description": "Only reads" },
        ],
        "state": state,
    })
}

fn ready() -> Value {
    json!({ "kind": "ready", "path": "/bin/fake", "version": "2.1.0" })
}

impl Room {
    fn offers(&mut self, agents: &[Value]) {
        let agents = serde_json::from_value(json!(agents)).expect("agents");
        self.desk.route(Event::Harnesses(agents));
        self.pump();
    }

    fn sets(&mut self, act: SettingsAct) {
        self.desk.intend(SETTINGS, Intent::Settings { act });
        self.pump();
    }

    fn settings(&self) -> Settings {
        self.desk.settings_shown()
    }

    fn told_of(&mut self, state: &Value) -> (Program, Settings) {
        self.offers(&[agent("fake", state)]);
        let settings = self.settings();
        (settings.harnesses[0].clone(), settings)
    }

    fn asked_again(&self) -> usize {
        let commands = self.to_agents().into_iter();
        commands
            .filter(|command| matches!(command, Command::Refresh {}))
            .count()
    }
}

fn program(state: &str, version: Option<&str>, path: Option<&str>) -> Program {
    Program {
        id: "fake".to_string(),
        name: "Fake agent".to_string(),
        version: version.map(str::to_string),
        state: state.to_string(),
        is_trouble: false,
        paths: path.map(str::to_string).into_iter().collect(),
        sentence: None,
        command: None,
    }
}

fn troubled(program: Program, sentence: &str) -> Program {
    Program {
        is_trouble: true,
        sentence: Some(sentence.to_string()),
        command: Some("get fake".to_string()),
        ..program
    }
}

#[test]
fn an_agent_says_how_it_stands_and_what_to_do() {
    let mut room = Room::new();
    let (told, settings) = room.told_of(&ready());
    let expected = program("Ready", Some("2.1.0"), Some("/bin/fake"));
    assert_eq!((told, settings.hint), (expected, None));

    let (told, settings) = room.told_of(&json!({ "kind": "missing" }));
    let missing = program("CLI missing", None, None);
    assert_eq!(told, troubled(missing, "It was not found on your PATH."));
    assert_eq!(settings.hint.as_deref(), Some(NEW_FOLDER));
    let none = "Shown once an agent is ready.";
    assert_eq!(settings.no_modes.as_deref(), Some(none));

    let old = json!({ "kind": "tooOld", "path": "/bin/fake", "version": "1.9.0" });
    let old_told = program("CLI too old", Some("1.9.0"), Some("/bin/fake"));
    let sentence = "Version 1.9.0 is installed, 2.0.0 or newer is needed.";
    assert_eq!(room.told_of(&old).0, troubled(old_told, sentence));

    let unusable = json!({ "kind": "unusable", "path": "/bin/fake", "reason": "it crashed." });
    let unusable_told = program("CLI not working", None, Some("/bin/fake"));
    let sentence = "It did not report its version: it crashed.";
    assert_eq!(room.told_of(&unusable).0, troubled(unusable_told, sentence));
}

#[test]
fn the_server_says_why_it_does_not_run() {
    let mut room = Room::new();
    let starting = room.settings();
    assert_eq!(starting.server.state, "Starting");
    assert!(starting.is_checking);
    let not_checked = "Checked once the agent server runs.";
    assert_eq!(starting.no_harnesses.as_deref(), Some(not_checked));
    let no_modes = "Shown once the agent server runs.";
    assert_eq!(starting.no_modes.as_deref(), Some(no_modes));

    room.offers(&[agent("fake", &ready())]);
    let running = room.settings();
    assert_eq!(running.server.state, "Running");
    assert_eq!((running.no_harnesses, running.no_modes), (None, None));

    let reason = Failure {
        message: String::new(),
        stderr: String::new(),
    };
    room.desk.route(Event::Closed { reason });
    let failed = room.settings();
    assert_eq!(failed.server.state, "Failed");
    let sentence = "The agent server has stopped.";
    assert_eq!(failed.server.sentence.as_deref(), Some(sentence));
    assert_eq!(failed.server.command, None);
    assert!(failed.harnesses.is_empty() && failed.no_harnesses.is_some());

    room.desk.start_server(Survey::default());
    let missing = room.settings();
    assert_eq!(missing.server.name, "Bun or Node");
    assert_eq!(missing.server.state, "Runtime missing");
    let sentence = missing.server.sentence.expect("what is missing");
    assert!(sentence.starts_with("Neither Bun "), "{sentence}");
    assert!(missing.server.command.is_some());
    assert_eq!(missing.hint.as_deref(), Some(NEW_FOLDER));
}

#[test]
fn checking_again_asks_the_server_once_until_it_answers() {
    let mut room = Room::with(1, Some(1));
    room.to_agents();
    room.sets(SettingsAct::CheckAgain);
    room.sets(SettingsAct::CheckAgain);
    assert_eq!(room.asked_again(), 1);
    assert!(room.settings().is_checking);

    room.offers(&[agent("fake", &ready())]);
    assert!(!room.settings().is_checking);
    room.sets(SettingsAct::CheckAgain);
    assert_eq!(room.asked_again(), 1);

    room.desk.route(Event::Closed {
        reason: Failure {
            message: "gone".to_string(),
            stderr: String::new(),
        },
    });
    assert!(!room.settings().is_checking);
    assert_eq!(room.open(), Some(1));
    assert!(room.desk.window(MAIN).is_some());
}
