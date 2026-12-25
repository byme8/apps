use std::collections::HashMap;

use flume::{Receiver, Sender};
use serde_json::Value;

use super::fixture;
use crate::server::command::Command;
use crate::server::event::{ConfigOption, Event, Opened, OptionValue};
use crate::thread::ThreadId;

pub struct Hand {
    commands: Receiver<Command>,
    events: Sender<Event>,
    options: HashMap<ThreadId, Vec<ConfigOption>>,
    heard: Vec<Command>,
    pub refuses_options: bool,
    pub refuses_prompts: bool,
    pub holds_openings: bool,
    pub loses_sessions: bool,
    pub read: Vec<String>,
    held: Vec<Command>,
}

impl Hand {
    pub fn new(commands: Receiver<Command>, events: Sender<Event>) -> Self {
        let hand = Self {
            commands,
            events,
            options: HashMap::new(),
            heard: Vec::new(),
            refuses_options: false,
            refuses_prompts: false,
            holds_openings: false,
            loses_sessions: false,
            read: Vec::new(),
            held: Vec::new(),
        };
        hand.say(Event::Harnesses(fixture::harnesses()));
        hand
    }

    pub fn say(&self, event: Event) {
        let _ = self.events.send(event);
    }

    pub fn answer(&mut self) -> bool {
        let commands: Vec<Command> = self.commands.try_iter().collect();
        for command in &commands {
            self.answer_to(command);
        }
        let has_answered = !commands.is_empty();
        self.heard.extend(commands);
        has_answered
    }

    pub fn commands(&self) -> Receiver<Command> {
        self.commands.clone()
    }

    pub fn open_held(&mut self) {
        self.holds_openings = false;
        for command in std::mem::take(&mut self.held) {
            self.answer_to(&command);
        }
    }

    fn answer_to(&mut self, command: &Command) {
        match command.clone() {
            Command::Create { .. } | Command::Resume { .. } if self.holds_openings => {
                self.held.push(command.clone());
            }
            Command::Create {
                thread, harness, ..
            } => {
                let session = match harness.as_str() {
                    "fake" => format!("session-{}", thread.0),
                    other => format!("{other}-session-{}", thread.0),
                };
                self.open(thread, session);
            }
            Command::Resume { thread, .. } if self.loses_sessions => {
                self.say(Event::Opening { thread });
                let gone = serde_json::json!({ "event": "failed", "data": {
                    "kind": "gone",
                    "message": "The agent no longer has this conversation.",
                    "detail": "",
                    "sessionEnded": true,
                }});
                self.update(thread, gone);
            }
            Command::Resume {
                thread, session, ..
            } => self.open(thread, session),
            Command::Prompt { thread, .. } if self.refuses_prompts => {
                let refused = serde_json::json!({ "event": "failed", "data": {
                    "kind": "agent",
                    "message": "The agent did not take the message.",
                    "detail": "",
                    "sessionEnded": false,
                }});
                self.update(thread, refused);
            }
            Command::Prompt {
                thread, message, ..
            }
            | Command::Steer {
                thread, message, ..
            } => self.say(Event::Taken { thread, message }),
            Command::Answer {
                thread, request, ..
            }
            | Command::Reply {
                thread, request, ..
            } => self.say(Event::RequestAnswered {
                thread,
                request,
                refused: None,
            }),
            Command::SetOption {
                thread,
                option,
                value,
            } => {
                let outcome = if self.refuses_options {
                    Err("It is not offered now.".to_string())
                } else {
                    Ok(self.set(thread, &option, value))
                };
                self.say(Event::OptionAnswered {
                    thread,
                    option,
                    outcome,
                });
            }
            Command::Close { thread } => self.say(Event::Ended { thread }),
            _ => {}
        }
    }

    fn open(&mut self, thread: ThreadId, session: String) {
        let options = self.options.entry(thread).or_insert_with(fixture::options);
        let options = options.clone();
        self.say(Event::Opening { thread });
        let opened = Opened {
            session,
            options,
            mark: None,
            read: self.read.clone(),
        };
        self.say(Event::Opened { thread, opened });
    }

    fn set(&mut self, thread: ThreadId, id: &str, value: OptionValue) -> Vec<ConfigOption> {
        let options = self.options.entry(thread).or_insert_with(fixture::options);
        if let Some(option) = options.iter_mut().find(|option| option.id == id) {
            option.value = Some(value);
        }
        options.clone()
    }

    pub fn update(&self, thread: ThreadId, update: Value) {
        let update = serde_json::from_value(update).expect("an update in the server's shape");
        self.say(Event::Update { thread, update });
    }

    pub fn heard(&self, method: &str) -> Vec<Value> {
        let told = self.heard.iter().map(serde_json::to_value);
        let told = told.map(|told| told.expect("a command in the protocol's shape"));
        told.filter(|told| told["method"] == method)
            .map(|mut told| told["params"].take())
            .collect()
    }
}
