use crate::thread::Thread;
use crate::thread::sub_agents::run::Run;
use crate::thread::topics::{Preparing, Told};
use crate::thread::transcript::Entry;

pub struct Source<'a> {
    pub entries: &'a [Entry],
    pub thread: &'a Thread,
    pub is_working: bool,
    is_run: bool,
}

impl<'a> Source<'a> {
    pub fn of_thread(thread: &'a Thread) -> Self {
        Self {
            entries: thread.transcript().entries(),
            thread,
            is_working: thread.in_turn(),
            is_run: false,
        }
    }

    pub fn of_run(thread: &'a Thread, run: &'a Run) -> Self {
        Self {
            entries: run.entries(),
            thread,
            is_working: run.about.is_working(),
            is_run: true,
        }
    }

    pub fn told(&self, key: u64) -> &'a [Told] {
        if self.is_run {
            &[]
        } else {
            self.thread.told_at(key)
        }
    }

    pub fn preparing(&self) -> Option<Preparing> {
        self.thread.preparing().filter(|_| !self.is_run)
    }
}
