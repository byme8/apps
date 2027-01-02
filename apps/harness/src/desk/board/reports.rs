use std::collections::BTreeMap;
use std::time::Duration;

use crate::desk::Desk;
use crate::desk::talk::Talk;
use crate::desk::timers::Purpose;
use crate::store::standing::{Placing, Standing};
use crate::thread::ThreadId;
use crate::thread::ending::{Course, End};

const GRACE: Duration = Duration::from_secs(2);

#[derive(Clone, Debug)]
pub struct Placed {
    pub standing: Standing,
    pub line: String,
    pub placing: Placing,
}

#[derive(Default)]
pub struct Reports {
    given: BTreeMap<ThreadId, Placed>,
    kept: BTreeMap<ThreadId, End>,
}

pub(super) enum Said {
    Nothing,
    Working,
    Stands(Placed),
}

impl Reports {
    pub fn give(&mut self, thread: ThreadId, placed: Placed) {
        self.given.insert(thread, placed);
    }

    pub fn keeps(&self, thread: ThreadId) -> bool {
        self.kept.contains_key(&thread)
    }

    fn end(&mut self, thread: ThreadId, course: &Course) -> Said {
        if *course == Course::Rests {
            return Said::Nothing;
        }
        self.kept.remove(&thread);
        let given = self.given.remove(&thread);
        let (Some(placed), Course::Ended(end)) = (given, course) else {
            return Said::Nothing;
        };
        match end {
            End::Replied(_) | End::Silent if placed.standing != Standing::Working => {
                Said::Stands(placed)
            }
            End::Replied(_) => {
                self.kept.insert(thread, end.clone());
                Said::Working
            }
            End::Silent => {
                self.kept.insert(thread, End::Replied(placed.line));
                Said::Working
            }
            End::Cleared | End::Stopped(_) | End::Failed(_) => Said::Nothing,
        }
    }
}

impl Desk {
    pub(super) fn said_at_end(&mut self, thread: ThreadId, course: &Course) -> Said {
        let said = self.reports.end(thread, course);
        if !self.reports.keeps(thread) {
            self.timers.clear(Purpose::Kept(thread));
        }
        said
    }

    fn works_on(&self, thread: ThreadId) -> bool {
        let is_busy = |talk: &Talk| talk.thread.is_busy() || talk.sends_itself();
        self.background.works(thread) || self.talks.get(&thread).is_some_and(is_busy)
    }

    pub(in crate::desk) fn mind_kept(&mut self) {
        let store = &self.store;
        let is_there = |thread: &ThreadId| store.thread(*thread).is_some();
        self.reports.given.retain(|thread, _| is_there(thread));
        self.reports.kept.retain(|thread, _| is_there(thread));
        let kept: Vec<ThreadId> = self.reports.kept.keys().copied().collect();
        for thread in kept {
            let purpose = Purpose::Kept(thread);
            if self.works_on(thread) {
                self.timers.clear(purpose);
            } else {
                self.timers.set_once(purpose, GRACE);
            }
        }
    }

    pub(in crate::desk) fn let_go(&mut self, thread: ThreadId) {
        if self.works_on(thread) {
            return;
        }
        if let Some(end) = self.reports.kept.remove(&thread) {
            self.turned(thread, Course::Ended(end));
            self.tend(thread);
        }
    }
}
