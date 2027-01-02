use serde_json::{Value, json};

use super::{LONGEST_WAIT, MAIN, Room};
use crate::desk::timers::Purpose;
use crate::desk::{Note, WindowName};
use crate::link::change::{Batch, Change};
use crate::link::intent::{Decision, Intent, Typed};
use crate::link::threads::{Dialog, ListItem, Mark};
use crate::server::command::Command;
use crate::server::event::{Event, Opened};
use crate::store::record::{Record, Saved};
use crate::store::tests::support::{Scratch, record};
use crate::thread::ThreadId;
use crate::thread::transcript::Content;

pub fn saved(scratch: &Scratch, threads: u64, open: Option<u64>) -> Saved {
    let project = scratch.file("project");
    let thread = |id| Record {
        harness: "fake".to_string(),
        session: None,
        folder: project.clone(),
        ..record(id, "")
    };
    Saved {
        next: threads + 1,
        threads: (1..=threads).map(thread).collect(),
        open: open.map(ThreadId),
        ..Saved::default()
    }
}

pub fn ended() -> Value {
    json!({ "event": "turnEnded", "data": { "reason": "endTurn" } })
}

pub fn said(text: &str) -> Value {
    json!({ "event": "text", "data": { "messageId": "said", "text": text } })
}

pub fn asks_permission(request: u64) -> Value {
    json!({ "event": "permission", "data": {
        "request": request,
        "tool": { "id": "run", "title": "Runs" },
        "choices": [{ "id": "yes", "name": "Allow", "allows": true }],
    } })
}

impl Room {
    pub fn serves(&mut self) {
        let harnesses = serde_json::from_value(json!([{
            "id": "fake", "name": "Fake agent", "colour": "#4f39f6",
            "installCommand": "", "signInCommand": "",
            "minVersion": "1.0.0", "steering": true, "images": true,
            "modes": [], "state": { "kind": "ready", "path": "/fake", "version": "1.0.0" },
        }]));
        self.desk
            .route(Event::Harnesses(harnesses.expect("an agent")));
        self.pump();
    }

    pub fn pump(&mut self) {
        loop {
            self.desk.settle();
            self.desk.leave_when_stopped(&self.notes);
            let mut talks = self.desk.talks.values();
            let is_reading = talks.any(|talk| talk.has_to_deliver() && !talk.thread.is_busy());
            let note = if is_reading {
                self.notes.recv_timeout(LONGEST_WAIT).ok()
            } else {
                self.notes.try_recv().ok()
            };
            match note {
                Some(note) => self.desk.take(note),
                None => return,
            }
        }
    }

    pub fn does(&mut self, intent: Intent) {
        self.intend(intent);
        self.pump();
    }

    pub fn goes_to(&mut self, thread: u64) {
        self.does(Intent::Open { thread });
    }

    pub fn typed_in(&self, thread: u64, text: &str) -> Typed {
        let talks = &self.desk.talks;
        let talk = talks.get(&ThreadId(thread));
        Typed {
            thread,
            composed: talk.map_or(1, |talk| talk.draft.composed().number),
            text: text.to_string(),
        }
    }

    pub fn starts_turn(&mut self, text: &str) {
        let thread = self.thread();
        self.sets_off(thread, text);
        assert_eq!(self.mark(thread), Mark::Working);
    }

    pub fn sets_off(&mut self, thread: u64, text: &str) {
        self.does(Intent::Send(self.typed_in(thread, text)));
        self.opens(thread);
        for command in self.to_agents() {
            if let Command::Prompt {
                thread, message, ..
            } = command
            {
                self.desk.route(Event::Taken { thread, message });
            }
        }
        self.pump();
    }

    pub fn opens(&mut self, thread: u64) {
        let of = ThreadId(thread);
        self.desk.route(Event::Opening { thread: of });
        let opened = Opened {
            session: format!("session-{thread}"),
            options: Vec::new(),
            mark: None,
            read: Vec::new(),
        };
        self.desk.route(Event::Opened { thread: of, opened });
        self.pump();
    }

    pub fn hears(&mut self, thread: u64, update: Value) {
        let update = serde_json::from_value(update).expect("an update");
        let thread = ThreadId(thread);
        self.desk.route(Event::Update { thread, update });
        self.pump();
    }

    pub fn has_ended(&mut self, thread: u64) {
        let thread = ThreadId(thread);
        self.desk.route(Event::Ended { thread });
        self.pump();
    }

    pub fn is_due(&mut self, purpose: Purpose) {
        assert!(self.desk.timers.has(purpose), "{purpose:?} is not set");
        self.desk.timers.set(purpose, std::time::Duration::ZERO);
        self.pump();
    }

    pub fn to_agents(&self) -> Vec<Command> {
        let commands = self.commands.try_iter();
        commands
            .filter(|command| !matches!(command, Command::Limits { .. } | Command::Offer { .. }))
            .collect()
    }

    pub fn closed(&self) -> Vec<u64> {
        let closed = self.to_agents().into_iter();
        let closed = closed.filter_map(|command| match command {
            Command::Close { thread } => Some(thread.0),
            _ => None,
        });
        closed.collect()
    }

    pub fn hears_host(&self) -> Vec<String> {
        self.told.try_iter().collect()
    }

    pub fn mark(&mut self, thread: u64) -> Mark {
        self.desk.hear_touched();
        self.desk.refresh_list();
        let items = &self.desk.listing.items;
        let rows = items.iter().filter_map(|entry| match &entry.item {
            ListItem::Thread(row) => Some(row),
            ListItem::Section { .. } | ListItem::Group(_) | ListItem::Run(_) => None,
        });
        let mut own = rows.filter(|row| row.id == thread);
        own.next().expect("a row").mark
    }

    pub fn record(&self, thread: u64) -> Option<&Record> {
        self.desk.store.thread(ThreadId(thread))
    }

    pub fn kept_text(&self, thread: u64) -> String {
        let record = self.record(thread).expect("a thread that is kept");
        record.unsent.text.clone()
    }

    pub fn dialog(&self) -> Option<&Dialog> {
        let window = self.desk.window(MAIN)?;
        window.dialog.as_ref().map(|asking| &asking.dialog)
    }

    pub fn asked(&self) -> (u32, String, Vec<String>) {
        match self.dialog() {
            Some(Dialog::Confirm {
                number,
                title,
                sentences,
                ..
            }) => (*number, title.clone(), sentences.clone()),
            _ => panic!("no question"),
        }
    }

    pub fn decides(&mut self, choice: Decision) {
        let (dialog, ..) = self.asked();
        self.does(Intent::Decide { dialog, choice });
    }

    pub fn answers_flush(&mut self, batches: &[Batch], typed: Option<Typed>) {
        let number = flush_in(batches).expect("a flush");
        self.does(Intent::Flushed { number, typed });
    }

    pub fn note(&mut self, note: Note) {
        self.desk.take(note);
        self.pump();
    }

    pub fn flush_ends(&mut self) {
        self.is_due(Purpose::Flushed(WindowName::Main));
    }

    pub fn said_by(&self, thread: u64) -> Vec<String> {
        let entries = self.talk_of(thread).thread.transcript().entries().iter();
        let texts = entries.filter_map(|entry| match &entry.content {
            Content::Text(text) => Some(text.text.clone()),
            _ => None,
        });
        texts.collect()
    }
}

pub fn flush_in(batches: &[Batch]) -> Option<u32> {
    let mut changes = batches.iter().flat_map(|batch| &batch.changes);
    changes.find_map(|change| match change {
        Change::Flush { number } => Some(*number),
        _ => None,
    })
}
