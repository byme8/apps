use std::sync::Arc;

use super::entry::{Content, Delivery, Entry, Speaker, Text};
use super::{Transcript, find};
use crate::server::event::{StopReason, Update, Usage};
use crate::thread::context::note::grouped;
use crate::thread::message::MessageId;

pub const REFUSED: &str = "The agent refused to continue. Your last message and this reply are left out of the next turn.";

const CLEAR: &str = "/clear";
const CLEARED: &str = "The conversation was cleared here. No agent sees the messages above.";
const FORGOTTEN: &str = "started a new conversation here and does not remember the messages above.";

pub fn is_clear(text: &str) -> bool {
    text.trim() == CLEAR
}

pub fn words_of(reason: StopReason) -> Option<&'static str> {
    match reason {
        StopReason::EndTurn => None,
        StopReason::Cancelled => Some("Stopped"),
        StopReason::MaxTokens => Some("The reply ended at the token limit."),
        StopReason::MaxTurnRequests => {
            Some("The turn ended at the limit of requests to the model in one turn.")
        }
        StopReason::Refusal => Some(REFUSED),
        StopReason::Unknown => Some("The turn ended for a reason this version does not know."),
    }
}

fn answers(entry: &Entry) -> bool {
    matches!(entry.content, Content::Tool(_) | Content::Page(_)) || entry.is_from(Speaker::Agent)
}

pub(super) fn heed_clears(entries: &mut [Entry]) {
    let mut cleared = None;
    for at in 0..entries.len() {
        let Some(text) = entries[at].text_mut() else {
            continue;
        };
        match text.speaker {
            Speaker::User => {
                let clears = text.from.is_none() && is_clear(&text.text);
                cleared = clears.then_some(at);
            }
            Speaker::Note if cleared.is_some() && text.text.ends_with(FORGOTTEN) => {
                text.speaker = Speaker::Break;
                if let Some(clear) = cleared.and_then(|at| entries[at].text_mut()) {
                    clear.delivery = Delivery::Delivered;
                }
            }
            _ => {}
        }
    }
}

pub(super) struct Compacted {
    key: u64,
    before: usize,
    line: String,
}

impl Transcript {
    pub fn note(&mut self, text: impl Into<String>) {
        self.remark(Speaker::Note, text);
    }

    pub fn remark(&mut self, speaker: Speaker, text: impl Into<String>) -> u64 {
        self.push(Content::Text(Text::new(speaker, None, text.into())));
        self.last
    }

    pub(super) fn compacted(&mut self, id: String, is_automatic: bool, before: usize) {
        let how = if is_automatic { " automatically" } else { "" };
        let tokens = grouped(before);
        let line = format!("Context compacted{how} at {tokens} tokens");
        let text = Text::new(Speaker::Compaction, Some(id), line.clone());
        self.push(Content::Text(text));
        self.unmeasured = Some(Compacted {
            key: self.last,
            before,
            line,
        });
    }

    pub(super) fn shrank(&mut self, usage: &Usage) {
        let used = usize::try_from(usage.used).unwrap_or(usize::MAX);
        let Some(told) = self.unmeasured.take_if(|told| used < told.before) else {
            return;
        };
        let Ok(at) = find(&self.entries, told.key) else {
            return;
        };
        let sizes = format!(": {} → {}", grouped(told.before), grouped(used));
        if let Some(text) = self.entries[at].text_mut() {
            let line = told
                .line
                .replace(&format!(" at {}", grouped(told.before)), &sizes);
            text.text = text.text.replacen(&told.line, &line, 1);
            self.entries[at].rewritten();
            self.touch(at);
        }
    }

    pub(super) fn summarised(&mut self, id: &str, summary: &str) {
        let is_meant = |entry: &Entry| {
            entry.text().is_some_and(|text| {
                text.speaker == Speaker::Compaction && text.message_id.as_deref() == Some(id)
            })
        };
        let Some(at) = self.entries.iter().rposition(is_meant) else {
            return;
        };
        if let Some(text) = self.entries[at].text_mut()
            && !text.text.contains("\n\n")
        {
            text.text.push_str("\n\n");
            text.text.push_str(summary);
            self.touch(at);
        }
    }

    pub fn note_before(&mut self, held: Option<MessageId>, note: String) {
        self.remark_before(held, Speaker::Note, note);
    }

    fn remark_before(&mut self, held: Option<MessageId>, speaker: Speaker, note: String) {
        self.put_before(held, |transcript| {
            transcript.remark(speaker, note);
        });
    }

    fn put_before(&mut self, held: Option<MessageId>, put: impl FnOnce(&mut Self)) {
        let held = held.and_then(|id| self.withdraw(id));
        put(self);
        if let Some(held) = held {
            self.push(held.content);
        }
    }

    pub fn take_late(&mut self, held: Option<MessageId>, from: &Arc<str>, update: Update) {
        let now = self.harness.clone();
        self.put_before(held, |transcript| {
            transcript.speak_for(from);
            transcript.take(update);
            transcript.speak_for(&now);
        });
    }

    pub fn break_off(&mut self, held: Option<MessageId>) {
        let is_held =
            |entry: &&Entry| held.is_some() && entry.text().is_some_and(|text| text.sent == held);
        let last = self.entries.iter().rev().find(|entry| !is_held(entry));
        if last.is_some_and(|last| !last.is_from(Speaker::Break)) {
            self.remark_before(held, Speaker::Break, CLEARED.to_string());
        }
    }

    pub fn last_break(&self) -> u64 {
        let mut entries = self.entries.iter().rev();
        let last = entries.find(|entry| entry.is_from(Speaker::Break));
        last.map_or(0, |entry| entry.key)
    }

    pub fn has_context(&self) -> bool {
        let entries = self.entries.iter().rev();
        let mut since = entries.take_while(|entry| !entry.is_from(Speaker::Break));
        since.any(|entry| entry.is_from(Speaker::Context))
    }

    pub fn key_of(&self, id: MessageId) -> Option<u64> {
        Some(self.entries[self.said_at(id)?].key)
    }

    pub fn turn_key(&self) -> Option<u64> {
        let entry = self.entries.get(self.turn_start())?;
        entry.opens_turn().then_some(entry.key)
    }

    pub fn is_answered(&self, id: MessageId) -> bool {
        self.said_at(id)
            .is_some_and(|at| self.entries[at..].iter().any(answers))
    }

    pub fn withdraw_note(&mut self, key: u64) {
        if let Ok(at) = find(&self.entries, key) {
            let entry = self.entries.remove(at);
            self.changes.note(key);
            self.ledger.withdrawn(&entry);
        }
    }

    pub fn end_turn(&mut self, reason: StopReason) {
        if let Some(words) = words_of(reason) {
            self.note(words);
        }
    }
}
