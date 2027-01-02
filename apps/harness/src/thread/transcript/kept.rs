use std::collections::BTreeMap;

use super::changes::Changes;
use super::entry::{Content, Delivery, Entry, Text};
use super::notes::{heed_clears, is_clear};
use super::{Transcript, find};
use crate::thread::message::{Message, MessageId};
use crate::thread::opening::offer::Offer;
use crate::thread::pins::Pin;
use crate::thread::session::SessionState;
use crate::thread::sub_agents::{KeptRun, now};
use crate::thread::topics::{Told, Topic};

#[derive(Default)]
pub struct Kept {
    pub last: u64,
    pub entries: Vec<Entry>,
    pub sessions: BTreeMap<String, SessionState>,
    pub topics: Vec<Topic>,
    pub pins: Vec<Pin>,
    pub told: BTreeMap<u64, Vec<Told>>,
    pub offer: Option<Offer>,
    pub sub_agents: Vec<KeptRun>,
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
        from: text.from.clone(),
        how: text.how,
        by_guest: false,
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
    pub fn kept(last: u64, mut entries: Vec<Entry>) -> (Self, Undelivered) {
        heed_clears(&mut entries);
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
                        tool.lose_run();
                        if tool.forget_old_script(now()) {
                            transcript.ledger.touched(entry.key);
                        }
                    }
                    entry.revision = transcript.changes.note(entry.key);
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

    pub fn takes_the_place_of(mut self, old: &Self) -> Self {
        let before = old.changes.revision();
        self.changes = Changes::after(&old.changes, &self.changes);
        for entry in &mut self.entries {
            entry.revision += before;
        }
        self
    }

    pub fn known_up_to(&self, id: &str) -> Option<u64> {
        let mut entries = self.entries.iter().rev();
        let said = entries.find(|entry| uuid(entry) == Some(id))?;
        let clears = |text: &Text| text.from.is_none() && is_clear(&text.text);
        let is_clear = said.text().is_some_and(clears);
        (!is_clear).then_some(said.key)
    }

    pub fn deliver(&mut self, id: MessageId) {
        if let Some(at) = self.said_at(id)
            && self.entries[at].delivery() != Delivery::Delivered
        {
            deliver(&mut self.entries[at]);
            self.touch(at);
        }
    }

    pub(super) fn read(&mut self, id: MessageId) {
        if let Some(at) = self.said_at(id)
            && let Some(text) = self.entries[at].text_mut()
        {
            text.is_read = true;
            self.redraw(at);
        }
    }

    pub fn set_aside(&mut self, id: MessageId) {
        if let Some(at) = self.said_at(id) {
            let entry = self.entries.remove(at);
            self.changes.note(entry.key);
            self.aside.push(entry);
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

    pub(super) fn put(&mut self, entry: Entry) {
        if let Err(at) = find(&self.entries, entry.key) {
            self.entries.insert(at, entry);
            self.touch(at);
        }
    }
}
