mod acting;
mod forms;
mod logging;
mod saving;
mod scenes;
mod waking;
mod whys;

use flume::Receiver;
use serde_json::{Value, json};

use super::{MAIN, Room};
use crate::desk::console::ByHand;
use crate::desk::windows::Window;
use crate::desk::{Note, WindowName};
use crate::link::beside::console::{ConsoleAct, ConsoleState, Ending, Filled, Kind, LogEntry};
use crate::link::change::Batch;
use crate::link::intent::Intent;
use crate::server::command::Command;
use crate::server::event::Event;
use crate::server::manual::{Finish, ManualEvent, Speed};
use crate::thread::ThreadId;

const CONSOLE: WindowName = WindowName::Console;
const FAST: Speed = Speed::Fast;

struct AtConsole {
    room: Room,
    batches: Receiver<Batch>,
}

fn state(changes: &Value) -> Value {
    let mut state = json!({
        "inTurn": false, "paused": false, "living": true, "canSave": false,
        "tools": [], "requests": [],
    });
    let own = state.as_object_mut().expect("a state");
    own.extend(changes.as_object().expect("changes").clone());
    state
}

fn filled(kind: Kind, texts: &[&str]) -> Filled {
    Filled {
        kind,
        texts: texts.iter().map(|text| (*text).to_string()).collect(),
        asks: false,
        finish: Finish::Completed,
        questions: Vec::new(),
        steps: Vec::new(),
    }
}

impl AtConsole {
    fn new(threads: u64, open: Option<u64>) -> Self {
        Self::of(Room::with(threads, open))
    }

    fn of(mut room: Room) -> Self {
        room.desk.console = ByHand::new(true);
        room.desk.windows.push(Window::new(CONSOLE));
        let (changes, batches) = flume::unbounded();
        room.desk.take(Note::Subscribe {
            window: CONSOLE,
            send: Box::new(move |batch| changes.send(batch).is_ok()),
        });
        let mut at = Self { room, batches };
        at.shows();
        at
    }

    fn live(changes: &Value) -> Self {
        let mut at = Self::new(1, Some(1));
        at.plays("reply");
        at.room.opens(1);
        at.room.to_agents();
        at.hears(None, changes);
        at
    }

    fn shows(&mut self) -> &ConsoleState {
        self.room.pump();
        self.room.desk.show();
        &self.room.desk.console_shown().state
    }

    fn log(&mut self) -> Vec<&LogEntry> {
        self.shows();
        self.room.desk.console_shown().log.iter().collect()
    }

    fn lines(&mut self) -> Vec<String> {
        self.log().iter().map(|entry| entry.line.clone()).collect()
    }

    fn sent(&self) -> Vec<Value> {
        let batches = self.batches.try_iter();
        let changes = batches.flat_map(|batch| batch.changes);
        let written = changes.map(|change| serde_json::to_value(change).expect("a change"));
        let own = written.filter(|change| change["kind"] == "console");
        own.map(|change| change["change"].clone()).collect()
    }

    fn does(&mut self, act: ConsoleAct) {
        self.room.desk.intend(CONSOLE, Intent::Console { act });
        self.shows();
    }

    fn plays(&mut self, scenario: &str) {
        self.does(ConsoleAct::Play {
            thread: 1,
            scenario: scenario.to_string(),
            speed: FAST,
            hold: None,
        });
    }

    fn says(&mut self, text: &str) {
        self.does(ConsoleAct::Say {
            thread: 1,
            text: text.to_string(),
            speed: FAST,
        });
    }

    fn ends(&mut self, how: Ending) {
        self.does(ConsoleAct::End {
            thread: 1,
            how,
            speed: FAST,
        });
    }

    fn uses(&mut self, filled: Filled) -> Option<String> {
        self.sent();
        self.does(ConsoleAct::Use {
            thread: 1,
            form: 7,
            filled,
            speed: FAST,
        });
        self.used(7)
    }

    fn used(&self, form: u32) -> Option<String> {
        let mut used = self.sent().into_iter().filter(|one| one["kind"] == "used");
        let used = used.next().expect("an answer to the form");
        assert_eq!(used["form"], form);
        used["problem"].as_str().map(str::to_string)
    }

    fn tells(&mut self, event: ManualEvent) {
        self.room.desk.route(Event::Manual(event));
        self.shows();
    }

    fn hears(&mut self, what: Option<Value>, changes: &Value) {
        let now = json!({ "what": what, "state": state(changes) });
        let now = serde_json::from_value(now).expect("what was heard");
        let thread = ThreadId(1);
        self.tells(ManualEvent::Heard { thread, now });
    }

    fn acts(&self) -> Vec<Value> {
        let commands = self.room.to_agents().into_iter();
        let acts = commands.filter_map(|command| match command {
            Command::Act { act, .. } => Some(serde_json::to_value(act).expect("an act")),
            _ => None,
        });
        acts.collect()
    }

    fn act(&self) -> Value {
        let mut acts = self.acts();
        assert_eq!(acts.len(), 1);
        acts.remove(0)
    }
}

#[test]
fn without_a_console_nothing_is_kept_and_nothing_is_asked() {
    let mut room = Room::with(1, Some(1));
    room.serves();
    let asks = |command: &Command| matches!(command, Command::Scenarios {});
    assert!(!room.to_agents().iter().any(asks));
    room.opens(1);
    let console = room.desk.console_shown();
    assert!(console.kinds.is_empty() && console.log.is_empty());
}

#[test]
fn the_scenarios_are_asked_for_when_the_server_is_ready_and_say_what_to_try() {
    let mut at = AtConsole::new(1, Some(1));
    at.room.to_agents();
    at.room.serves();
    let commands = at.room.to_agents();
    assert!(matches!(commands[..], [Command::Scenarios {}]));

    let known = json!([
        { "name": "steps", "about": "Works", "group": "threads" },
        { "name": "steps", "about": "Works", "group": "saved" },
    ]);
    let known = serde_json::from_value(known).expect("scenarios");
    at.sent();
    at.tells(ManualEvent::Scenarios(known));
    let sent = at.sent();
    let list = &sent[0]["list"];
    assert_eq!(sent[0]["kind"], "scenarios");
    let tip = list[0]["tryThis"].as_str().expect("a hint");
    assert!(tip.starts_with("Try: steer a message into it."));
    assert_eq!(list[1]["tryThis"], Value::Null);
}

#[test]
fn a_whole_batch_holds_all_and_closing_leaves_harness() {
    let mut at = AtConsole::live(&json!({}));
    at.sent();
    at.room.desk.intend(CONSOLE, Intent::Again);
    at.shows();
    let sent = at.sent();
    let kinds: Vec<&Value> = sent.iter().map(|change| &change["kind"]).collect();
    assert_eq!(kinds, ["kinds", "scenarios", "state", "log"]);

    at.room.hears_host();
    at.room.desk.intend(CONSOLE, Intent::CloseWindow);
    at.room.note(Note::Closed { window: CONSOLE });
    assert_eq!(at.room.hears_host(), ["close console"]);
    assert!(at.room.desk.window(CONSOLE).is_none());
    assert_eq!(at.room.desk.open_in(MAIN), Some(ThreadId(1)));
    at.hears(None, &json!({ "inTurn": true }));
}

#[test]
fn the_console_follows_the_thread_that_is_open() {
    let mut at = AtConsole::new(2, Some(1));
    at.plays("reply");
    at.room.opens(1);
    let lines = at.lines();
    assert_eq!(lines.len(), 2);
    at.sent();
    at.room.goes_to(2);
    assert_eq!(at.shows().thread, Some(2));
    assert!(at.lines().is_empty());
    assert!(at.sent().iter().any(|change| change["kind"] == "log"));
    at.room.goes_to(1);
    assert_eq!(at.lines(), lines);
}
