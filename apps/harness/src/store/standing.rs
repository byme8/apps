use std::collections::BTreeMap;

use super::record::{Record, Saved};
use crate::thread::ThreadId;

pub const WAS_CLOSED: &str = "Harness was closed.";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Standing {
    Waiting,
    Working,
    Reply,
    Ready,
    Decide,
    Check,
    Parked,
    Stopped,
    Failed,
    Done,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PlacedBy {
    Agent,
    Model,
    User,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Placing {
    pub progress: String,
    pub is_risky: bool,
    pub placed_by: Option<PlacedBy>,
    pub is_cut_off: bool,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Awaited {
    pub thread: ThreadId,
    pub title: String,
    pub is_done: bool,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Origin {
    pub thread: ThreadId,
    pub title: String,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Task {
    pub after: Vec<Awaited>,
    pub forked_from: Option<Origin>,
}

impl Task {
    pub fn is_due(&self) -> bool {
        self.after.iter().all(|before| before.is_done)
    }

    pub fn names(&self, thread: ThreadId) -> bool {
        let mut after = self.after.iter();
        let origin = self.forked_from.as_ref();
        after.any(|before| before.thread == thread) || origin.is_some_and(|o| o.thread == thread)
    }

    pub fn keep_title(&mut self, thread: ThreadId, title: &str) {
        let after = self.after.iter_mut().filter(|b| b.thread == thread);
        let origin = self.forked_from.iter_mut().filter(|o| o.thread == thread);
        let titles = after.map(|b| &mut b.title);
        for kept in titles.chain(origin.map(|o| &mut o.title)) {
            *kept = title.to_string();
        }
    }
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Briefing {
    pub instructions: u64,
    pub tasks: BTreeMap<ThreadId, ToldTask>,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ToldTask {
    pub title: String,
    pub told: String,
    pub is_sure: bool,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Apparatus {
    pub is_on: bool,
    pub main: Option<ThreadId>,
    pub is_returned: bool,
}

impl Record {
    pub fn place(&mut self, standing: Standing, line: String) {
        self.standing = standing;
        self.line = line;
        self.placing = Placing::default();
    }

    pub fn was_cut_off(&mut self) {
        self.place(Standing::Ready, WAS_CLOSED.to_string());
        self.placing.is_cut_off = true;
        self.has_talked = true;
        self.unseen = true;
    }
}

impl Saved {
    pub(super) fn end_what_worked(&mut self, at: u64) -> bool {
        let working = self.threads.iter_mut();
        let working = working.filter(|record| record.standing == Standing::Working);
        let mut has_ended = false;
        for record in working {
            record.was_cut_off();
            record.since = at;
            has_ended = true;
        }
        has_ended
    }
}
