use super::entry::{Content, Delivery, Entry};
use super::{Transcript, find};
use crate::thread::message::{Message, MessageId};
use crate::thread::opening::offer::Offer;
use crate::thread::session::SessionState;

#[derive(Default)]
pub struct Kept {
    pub last: u64,
    pub entries: Vec<Entry>,
    pub session: Option<SessionState>,
    pub offer: Option<Offer>,
}

#[derive(Default)]
pub struct Undelivered {
    pub waiting: Vec<Message>,
    pub steered: Vec<(String, Message)>,
}

fn message(entry: &Entry) -> Option<Message> {
    entry.text().map(|text| Message {
        text: text.text.clone(),
        images: text.files.clone(),
    })
}

fn uuid(entry: &Entry) -> Option<&str> {
    entry.text()?.uuid.as_deref()
}

fn deliver(entry: &mut Entry) {
    if let Some(text) = entry.text_mut() {
        text.delivery = Delivery::Delivered;
    }
}

impl Transcript {
    pub fn kept(last: u64, entries: Vec<Entry>) -> (Self, Undelivered) {
        let mut transcript = Self {
            last: last.max(entries.last().map_or(0, |entry| entry.key)),
            ..Self::default()
        };
        let mut undelivered = Undelivered::default();
        for mut entry in entries {
            match entry.delivery() {
                Delivery::Delivered => {
                    if let Content::Tool(tool) = &mut entry.content {
                        tool.cancel();
                    }
                    transcript.revision += 1;
                    entry.revision = transcript.revision;
                    transcript.entries.push(entry);
                }
                Delivery::Steered => {
                    let steered = uuid(&entry).map(str::to_string).zip(message(&entry));
                    undelivered.steered.extend(steered);
                    transcript.aside.push(entry);
                }
                Delivery::Waiting => {
                    undelivered.waiting.extend(message(&entry));
                    transcript.ledger.withdrawn(&entry);
                }
            }
        }
        (transcript, undelivered)
    }

    pub fn deliver(&mut self, id: MessageId) {
        if let Some(at) = self.said_at(id)
            && self.entries[at].delivery() != Delivery::Delivered
        {
            deliver(&mut self.entries[at]);
            self.touch(at);
        }
    }

    pub fn set_aside(&mut self, id: MessageId) {
        if let Some(at) = self.said_at(id) {
            self.aside.push(self.entries.remove(at));
        }
    }

    pub fn withdraw_aside(&mut self, id: &str) {
        for entry in self.aside.extract_if(.., |entry| uuid(entry) == Some(id)) {
            self.ledger.withdrawn(&entry);
        }
    }

    pub fn settle_aside(&mut self, read: &[String]) {
        for mut entry in std::mem::take(&mut self.aside) {
            let is_read = uuid(&entry).is_some_and(|uuid| read.iter().any(|id| id == uuid));
            if is_read {
                deliver(&mut entry);
                self.put(entry);
            } else {
                self.ledger.withdrawn(&entry);
            }
        }
    }

    fn put(&mut self, entry: Entry) {
        if let Err(at) = find(&self.entries, entry.key) {
            self.entries.insert(at, entry);
            self.touch(at);
        }
    }
}
