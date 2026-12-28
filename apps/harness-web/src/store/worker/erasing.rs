use std::collections::{HashSet, VecDeque};
use std::path::Path;
use std::time::Duration;

use rust_database::Result;

use super::retry::Retry;
use crate::store::conversation::Open;
use crate::store::removal::{Erased, erase_some};
use crate::store::trouble::Trouble;
use crate::thread::ThreadId;

#[derive(Default)]
pub struct Erasing {
    waiting: VecDeque<ThreadId>,
    without_text: HashSet<ThreadId>,
    again: Retry,
}

impl Erasing {
    pub fn add(&mut self, thread: ThreadId) {
        self.waiting.push_back(thread);
    }

    pub fn threads(&self) -> impl Iterator<Item = ThreadId> {
        self.waiting.iter().copied()
    }

    #[cfg(test)]
    pub fn is_empty(&self) -> bool {
        self.waiting.is_empty()
    }

    pub fn has_text(&self) -> bool {
        self.waiting.len() > self.without_text.len()
    }

    pub fn is_due(&self) -> bool {
        self.has_text() || !self.waiting.is_empty() && !self.again.is_waiting()
    }

    pub fn pause(&self) -> Option<Duration> {
        if self.has_text() {
            return Some(Duration::ZERO);
        }
        if self.waiting.is_empty() {
            return None;
        }
        Some(self.again.left().unwrap_or_default())
    }

    fn next(&self) -> usize {
        let mut waiting = self.waiting.iter();
        let with_text = waiting.position(|thread| !self.without_text.contains(thread));
        with_text.unwrap_or(0)
    }

    pub fn step(&mut self, open: &Open, folder: &Path, trouble: &Trouble) -> Result<()> {
        let at = self.next();
        let Some(thread) = self.waiting.get(at).copied() else {
            return Ok(());
        };
        match erase_some(open, folder, thread.0)? {
            Erased::Some => {}
            Erased::Whole => {
                self.waiting.remove(at);
                if self.without_text.remove(&thread) {
                    self.again.worked();
                }
                if self.waiting.is_empty() {
                    trouble.set_unerased(None);
                }
            }
            Erased::Stuck(e) => {
                self.waiting.remove(at);
                self.waiting.push_back(thread);
                self.without_text.insert(thread);
                self.again.failed();
                trouble.set_unerased(Some(format!(
                    "A removed conversation is not erased yet: {e}. Harness tries again."
                )));
            }
        }
        Ok(())
    }
}
