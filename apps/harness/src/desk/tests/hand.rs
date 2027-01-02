use std::collections::HashMap;

use serde_json::{Value, json};

use super::Room;
use super::fixture::{self, failed};
use crate::link::intent::Intent;
use crate::link::threads::Mark;
use crate::server::command::Command;
use crate::server::event::{ConfigOption, Event, Opened, OptionValue};
use crate::store::record::Saved;
use crate::store::tests::support::Scratch;
use crate::thread::ThreadId;

#[derive(Default)]
pub struct Hand {
    pub offers: HashMap<String, Vec<ConfigOption>>,
    pub refuses_options: bool,
    pub refuses_prompts: bool,
    pub holds_openings: bool,
    pub loses_sessions: bool,
    pub holds_prompts: bool,
    pub read: Vec<String>,
    pub heard: Vec<Command>,
    options: HashMap<ThreadId, Vec<ConfigOption>>,
    held: Vec<Command>,
    pub calls: u64,
}

pub fn update(thread: ThreadId, update: Value) -> Event {
    let update = serde_json::from_value(update).expect("an update in the server's shape");
    Event::Update { thread, update }
}

impl Hand {
    fn answers_to(&mut self, command: &Command) -> Vec<Event> {
        match command.clone() {
            Command::Create { .. } | Command::Resume { .. } if self.holds_openings => {
                self.held.push(command.clone());
                Vec::new()
            }
            Command::Create {
                thread, harness, ..
            } => {
                let session = match harness.as_str() {
                    fixture::FIRST => format!("session-{}", thread.0),
                    other => format!("{other}-session-{}", thread.0),
                };
                self.opens(thread, &harness, session)
            }
            Command::Resume { thread, .. } if self.loses_sessions => {
                let mut gone = failed("The agent no longer has this conversation.", true);
                gone["data"]["kind"] = json!("gone");
                vec![Event::Opening { thread }, update(thread, gone)]
            }
            Command::Resume {
                thread,
                harness,
                session,
                fork,
                ..
            } => {
                let copied = fork.then(|| format!("fork-{}", thread.0));
                let session = copied.unwrap_or(session);
                self.opens(thread, &harness, session)
            }
            Command::Prompt { thread, .. } if self.refuses_prompts => {
                let refused = failed("The agent did not take the message.", false);
                vec![update(thread, refused)]
            }
            Command::Prompt { .. } | Command::Steer { .. } if self.holds_prompts => Vec::new(),
            Command::Prompt {
                thread, message, ..
            }
            | Command::Steer {
                thread, message, ..
            } => vec![Event::Taken { thread, message }],
            Command::Answer {
                thread, request, ..
            }
            | Command::Reply {
                thread, request, ..
            } => vec![Event::RequestAnswered {
                thread,
                request,
                refused: None,
            }],
            Command::SetOption {
                thread,
                option,
                value,
            } => vec![self.sets(thread, option, value)],
            Command::Close { thread } => vec![Event::Ended { thread }],
            _ => Vec::new(),
        }
    }

    fn opens(&mut self, thread: ThreadId, harness: &str, session: String) -> Vec<Event> {
        let offered = self.offers.get(harness).cloned();
        let options = self.options.entry(thread);
        let options = options.or_insert_with(|| offered.unwrap_or_else(fixture::options));
        let opened = Opened {
            session,
            options: options.clone(),
            mark: None,
            read: self.read.clone(),
        };
        vec![Event::Opening { thread }, Event::Opened { thread, opened }]
    }

    fn sets(&mut self, thread: ThreadId, option: String, value: OptionValue) -> Event {
        let options = self.options.entry(thread).or_default();
        let outcome = if self.refuses_options {
            Err("It is not offered now.".to_string())
        } else {
            if let Some(option) = options.iter_mut().find(|known| known.id == option) {
                option.value = Some(value);
            }
            Ok(options.clone())
        };
        Event::OptionAnswered {
            thread,
            option,
            outcome,
        }
    }
}

pub struct App {
    pub room: Room,
    pub hand: Hand,
}

pub fn launch(threads: u64, open: &[u64], change: impl FnOnce(&mut Saved)) -> App {
    let scratch = Scratch::new();
    let mut saved = fixture::saved(&scratch, threads, open);
    change(&mut saved);
    App::of(Room::keeping(scratch, saved))
}

impl App {
    pub fn of(room: Room) -> Self {
        let mut app = Self {
            room,
            hand: Hand::default(),
        };
        app.settle();
        app
    }

    pub fn restart(self) -> Self {
        Self::of(self.room.restart())
    }

    pub fn settle(&mut self) {
        loop {
            self.room.pump();
            let commands = self.room.to_agents();
            if commands.is_empty() {
                return;
            }
            for command in commands {
                for event in self.hand.answers_to(&command) {
                    self.room.desk.route(event);
                }
                self.hand.heard.push(command);
            }
        }
    }

    pub fn open_held(&mut self) {
        self.hand.holds_openings = false;
        for command in std::mem::take(&mut self.hand.held) {
            for event in self.hand.answers_to(&command) {
                self.room.desk.route(event);
            }
        }
        self.settle();
    }

    pub fn say(&mut self, event: Event) {
        self.room.desk.route(event);
        self.settle();
    }

    pub fn update(&mut self, thread: u64, what: Value) {
        self.say(update(ThreadId(thread), what));
    }

    pub fn does(&mut self, intent: Intent) {
        self.room.does(intent);
        self.settle();
    }

    pub fn sends(&mut self, text: &str) {
        let typed = self.room.typed_in(self.room.thread(), text);
        self.does(Intent::Send(typed));
    }

    pub fn starts_turn(&mut self, text: &str) {
        self.sends(text);
        assert_eq!(self.mark(self.room.thread()), Mark::Working);
    }

    pub fn works(&mut self, thread: u64) {
        self.does(Intent::Open { thread });
        self.starts_turn("go");
    }

    pub fn mark(&mut self, thread: u64) -> Mark {
        self.room.mark(thread)
    }

    pub fn told(&self, method: &str, field: &str) -> Vec<Value> {
        let told = self.hand.heard.iter().map(serde_json::to_value);
        let told = told.map(|told| told.expect("a command in the protocol's shape"));
        told.filter(|told| told["method"] == method)
            .map(|mut told| told["params"][field].take())
            .collect()
    }
}
