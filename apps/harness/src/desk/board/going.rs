use std::collections::BTreeMap;

use super::cards::{Column, UNKNOWN_AGENT};
use super::risks::risk_in;
use crate::desk::note::Note;
use crate::desk::{Desk, aside};
use crate::link::around::board::{BoardGoing, BoardWords};
use crate::pages::pack::words::words_in;
use crate::store::database::STOPPED_READING;
use crate::store::pages::PageFile;
use crate::store::record::Record;
use crate::store::standing::Standing;
use crate::thread::ThreadId;
use crate::thread::ending::{LastSaid, last_said};
use crate::thread::message::Message;
use crate::thread::transcript::Transcript;

const GO: &str = "Yes, go ahead.";
const GO_ON: &str = "Go on.";
const UNREAD: &str = "The end of the conversation could not be read.";

#[derive(Default)]
pub struct Going {
    reading: BTreeMap<ThreadId, bool>,
    pub shown: BoardGoing,
}

pub fn words_of_go(record: &Record) -> &'static str {
    if record.placing.is_cut_off { GO_ON } else { GO }
}

fn is_about(words: Option<&BoardWords>, thread: ThreadId) -> bool {
    words.is_some_and(|words| words.thread == thread.0)
}

impl Desk {
    fn ready(&self, thread: ThreadId) -> Option<&Record> {
        let is_on = self.store.saved().apparatus.is_on && self.leaving.is_none();
        let record = self.store.thread(thread).filter(|_| is_on)?;
        let card = self.card(record).filter(|_| record.is_listed())?;
        (card.column == Column::Ready && record.has_talked).then_some(record)
    }

    pub(super) fn look_before(&mut self, thread: ThreadId) {
        if self.ready(thread).is_some() {
            self.read_words(thread, false);
        }
    }

    pub(super) fn go(&mut self, thread: ThreadId, is_sure: bool) {
        if self.ready(thread).is_none() {
            return;
        }
        if is_sure && is_about(self.going.shown.ask.as_ref(), thread) {
            self.say_go(thread);
        } else {
            self.read_words(thread, true);
        }
    }

    pub(super) fn keep_back(&mut self) {
        self.going.shown.ask = None;
    }

    pub(super) fn drop_old_ask(&mut self) {
        let asked = self.going.shown.ask.as_ref();
        let asked = asked.map(|ask| ThreadId(ask.thread));
        if asked.is_some_and(|thread| self.ready(thread).is_none()) {
            self.keep_back();
        }
    }

    fn read_words(&mut self, thread: ThreadId, goes: bool) {
        if let Some(wants_to_go) = self.going.reading.get_mut(&thread) {
            *wants_to_go |= goes;
            return;
        }
        let said = self.talks.get(&thread).and_then(|talk| talk.last_said());
        if let Some(LastSaid::Words(words)) = said {
            self.know_words(thread, goes, Ok(words));
            return;
        }
        let Some(record) = self.store.thread(thread) else {
            return;
        };
        let conversations = self.store.conversations();
        let reading = said
            .is_none()
            .then(|| conversations.read(thread, &record.harness, &record.folder));
        let (inbox, data) = (self.inbox.clone(), self.store.folder().to_path_buf());
        self.going.reading.insert(thread, goes);
        aside("harness-words", move || {
            let read = || {
                let kept = reading.and_then(|reading| reading.recv().ok());
                let kept = kept.unwrap_or_else(|| Err(STOPPED_READING.to_string()))?;
                let (transcript, _) = Transcript::kept(kept.last, kept.entries);
                Ok(last_said(transcript.entries(), transcript.last_break()))
            };
            let page = |entry| words_in(&PageFile { thread, entry }.path(&data));
            let words = said.map_or_else(read, Ok).and_then(|said| said.words(page));
            let _ = inbox.send(Note::LastWords { thread, words });
        });
    }

    pub(in crate::desk) fn words_read(&mut self, thread: ThreadId, words: Result<String, String>) {
        if let Some(goes) = self.going.reading.remove(&thread) {
            self.know_words(thread, goes, words);
        }
    }

    fn know_words(&mut self, thread: ThreadId, goes: bool, words: Result<String, String>) {
        let is_unread = words.is_err();
        let text = words.unwrap_or_default();
        let Some(record) = self.ready(thread) else {
            return;
        };
        let names_risk = risk_in(&record.line).or(risk_in(&text)).is_some();
        let is_risky = is_unread || names_risk || record.placing.is_risky;
        let asked = match &*text {
            _ if is_unread => format!("{UNREAD}\n{}", record.line),
            "" => record.line.clone(),
            _ => text.clone(),
        };
        let words = |text| BoardWords {
            thread: thread.0,
            text,
        };
        self.going.shown.tip = (!text.is_empty()).then(|| words(text));
        if goes && is_risky {
            self.going.shown.ask = Some(words(asked));
        } else if goes {
            self.say_go(thread);
        }
    }

    fn say_go(&mut self, thread: ThreadId) {
        self.keep_back();
        let Some(record) = self.store.thread(thread) else {
            return;
        };
        let words = words_of_go(record);
        if self.is_unknown(record) {
            self.write_down(thread, |record| {
                record.standing = Standing::Failed;
                record.line = UNKNOWN_AGENT.to_string();
            });
            return;
        }
        if let Some(talk) = self.talk_mut(thread) {
            talk.say_go(words);
            self.save_unsent(thread);
            return;
        }
        self.store.edit(thread, |record| record.halted = false);
        let Some(fate) = self.store.thread(thread).map(|record| self.fate_in(record)) else {
            return;
        };
        self.store_message(thread, Message::plain(words), fate);
        self.go_on_in(thread, fate);
        if let Some(talk) = self.talk_mut(thread) {
            talk.going = Some(words);
        }
    }
}
