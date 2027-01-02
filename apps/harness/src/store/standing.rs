use super::record::{Record, Saved};
use crate::thread::ThreadId;
use crate::thread::unsent::Unsent;

pub const WAS_CLOSED: &str = "Harness was closed.";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Standing {
    Waiting,
    Working,
    Question,
    Result,
    Reply,
    Stopped,
    Failed,
    Done,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Apparatus {
    pub is_on: bool,
    pub main: Option<ThreadId>,
}

impl Record {
    pub fn was_cut_off(&mut self) {
        self.standing = Standing::Stopped;
        self.line = WAS_CLOSED.to_string();
        self.unseen = true;
    }

    pub fn keep_unsent(&mut self, unsent: Unsent, is_held: bool) {
        let has_grown = unsent.queue.len() > self.unsent.queue.len();
        if has_grown && is_held && self.standing == Standing::Done {
            self.standing = Standing::Reply;
        }
        self.unsent = unsent;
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
