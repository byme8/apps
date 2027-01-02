use std::collections::BTreeSet;

use super::entry::{Content, Delivery, Entry, Speaker, Text};
use super::page::Page;
use super::{Transcript, find};
use crate::server::event::PlanStep;
use crate::thread::message::{How, ImageFile, Sender};
use crate::thread::sub_agents::now;
use crate::thread::tool_call::ToolCall;

#[derive(Default)]
pub struct Collected {
    pub last: u64,
    pub entries: Vec<Change>,
    pub withdrawn: Vec<u64>,
}

#[derive(Clone)]
pub struct Change {
    pub position: u64,
    pub harness: String,
    pub at: Option<u64>,
    pub content: Changed,
}

#[derive(Clone)]
pub enum Changed {
    User(UserMessage),
    Grown(Grown),
    Tool(ToolCall),
    Plan(Vec<PlanStep>),
    Page(Page),
}

#[derive(Clone)]
pub struct UserMessage {
    pub text: String,
    pub uuid: Option<String>,
    pub files: Vec<ImageFile>,
    pub delivery: Delivery,
    pub is_steered: bool,
    pub from: Option<Sender>,
    pub how: Option<How>,
}

#[derive(Clone)]
pub struct Grown {
    pub speaker: Speaker,
    pub message_id: Option<String>,
    pub from: usize,
    pub text: String,
}

impl From<Changed> for Content {
    fn from(changed: Changed) -> Self {
        match changed {
            Changed::User(message) => Content::Text(Text {
                uuid: message.uuid,
                delivery: message.delivery,
                is_steered: message.is_steered,
                files: message.files,
                from: message.from,
                how: message.how,
                ..Text::new(Speaker::User, None, message.text)
            }),
            Changed::Grown(grown) => {
                Content::Text(Text::new(grown.speaker, grown.message_id, grown.text))
            }
            Changed::Tool(tool) => Content::Tool(tool),
            Changed::Plan(steps) => Content::Plan(steps),
            Changed::Page(page) => Content::Page(page),
        }
    }
}

#[derive(Default)]
pub(super) struct Ledger {
    touched: BTreeSet<u64>,
    withdrawn: Vec<u64>,
}

impl Ledger {
    pub fn is_empty(&self) -> bool {
        self.touched.is_empty() && self.withdrawn.is_empty()
    }

    pub fn touched(&mut self, key: u64) {
        self.touched.insert(key);
    }

    pub fn withdrawn(&mut self, entry: &Entry) {
        self.touched.remove(&entry.key);
        if entry.saved.is_some() {
            self.withdrawn.push(entry.key);
        }
    }
}

fn from_on(content: &Content, from: usize) -> Changed {
    match content {
        Content::Tool(tool) => Changed::Tool(tool.clone()),
        Content::Plan(steps) => Changed::Plan(steps.clone()),
        Content::Page(page) => Changed::Page(page.clone()),
        Content::Text(text) if text.speaker == Speaker::User => Changed::User(UserMessage {
            text: text.text.clone(),
            uuid: text.uuid.clone(),
            files: text.files.clone(),
            delivery: text.delivery,
            is_steered: text.is_steered,
            from: text.from.clone(),
            how: text.how,
        }),
        Content::Text(text) => Changed::Grown(Grown {
            speaker: text.speaker,
            message_id: text.message_id.clone(),
            from,
            text: text.text[from..].to_string(),
        }),
    }
}

fn changed(entry: &mut Entry) -> Option<Changed> {
    let length = entry.length();
    let before = entry.saved.replace(length);
    let grows = entry
        .text()
        .is_some_and(|text| text.speaker != Speaker::User);
    let is_same = grows && before == Some(length);
    (!is_same).then(|| from_on(&entry.content, before.unwrap_or(0)))
}

impl Transcript {
    pub fn has_unsaved(&self) -> bool {
        !self.ledger.is_empty()
    }

    pub fn copied(&self, note: String, taken: &[&str]) -> Collected {
        let is_taken = |entry: &&Entry| {
            let uuid = entry.text().and_then(|text| text.uuid.as_deref());
            entry.delivery() == Delivery::Delivered || uuid.is_some_and(|id| taken.contains(&id))
        };
        let copied = self.entries.iter().filter(is_taken).map(|entry| {
            let mut content = from_on(&entry.content, 0);
            if let Changed::User(message) = &mut content {
                message.delivery = Delivery::Delivered;
            }
            Change {
                position: entry.key,
                harness: entry.harness.to_string(),
                at: entry.at,
                content,
            }
        });
        let last = self.last + 1;
        let note = Change {
            position: last,
            harness: self.harness.to_string(),
            at: Some(now()),
            content: Changed::Grown(Grown {
                speaker: Speaker::Fork,
                message_id: None,
                from: 0,
                text: note,
            }),
        };
        Collected {
            last,
            entries: copied.chain([note]).collect(),
            withdrawn: Vec::new(),
        }
    }

    pub fn collect(&mut self) -> Collected {
        let Ledger { touched, withdrawn } = std::mem::take(&mut self.ledger);
        let mut entries = Vec::with_capacity(touched.len());
        for position in touched {
            let place = match find(&self.entries, position) {
                Ok(at) => self.entries.get_mut(at),
                Err(_) => self.aside.iter_mut().find(|entry| entry.key == position),
            };
            if let Some(entry) = place
                && let Some(content) = changed(entry)
            {
                entries.push(Change {
                    position,
                    harness: entry.harness.to_string(),
                    at: entry.at,
                    content,
                });
            }
        }
        Collected {
            last: self.last,
            entries,
            withdrawn,
        }
    }
}
