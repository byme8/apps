use std::fmt::Display;
use std::time::{Duration, Instant};

use rust_database::Result;

use super::{Storage, Worker};
use crate::store::conversation::{self, scripts};
use crate::store::now;
use crate::thread::ThreadId;

const PAUSE: Duration = Duration::from_secs(24 * 60 * 60);
const PAGE: u64 = 64;

struct Place {
    thread: ThreadId,
    next: u64,
    last: u64,
}

pub struct OldScripts {
    due: Instant,
    left: Vec<ThreadId>,
    place: Option<Place>,
}

impl Default for OldScripts {
    fn default() -> Self {
        Self {
            due: Instant::now(),
            left: Vec::new(),
            place: None,
        }
    }
}

impl OldScripts {
    pub fn pause(&self) -> Duration {
        if self.place.is_some() || !self.left.is_empty() {
            Duration::ZERO
        } else {
            self.due.saturating_duration_since(Instant::now())
        }
    }
}

fn skipped(thread: ThreadId, what: &str, why: impl Display) {
    let number = thread.0;
    eprintln!("old scripts of {what} in thread {number} were not looked for: {why}");
}

impl Worker {
    pub(super) fn forget_old_scripts(&mut self) -> Result<()> {
        if !self.old_scripts.pause().is_zero() {
            return Ok(());
        }
        if let Some(place) = self.old_scripts.place.take() {
            return self.forget_scripts_at(place);
        }
        if self.old_scripts.left.is_empty() {
            self.old_scripts.due = Instant::now() + PAUSE;
            self.old_scripts.left = self.stored.iter().copied().collect();
        }
        let Some(thread) = self.old_scripts.left.pop() else {
            return Ok(());
        };
        let Storage::Open(open) = &self.storage else {
            return Ok(());
        };
        if self.forgotten.contains(&thread) {
            return Ok(());
        }
        match scripts::last_entry(&open.view()?, thread) {
            Ok(last) => {
                self.old_scripts.place = last.map(|last| Place {
                    thread,
                    next: 0,
                    last,
                });
            }
            Err(e) => skipped(thread, "everything", e),
        }
        Ok(())
    }

    fn forget_scripts_at(&mut self, place: Place) -> Result<()> {
        let Place { thread, next, last } = place;
        let Storage::Open(open) = &self.storage else {
            return Ok(());
        };
        if self.forgotten.contains(&thread) {
            return Ok(());
        }
        let view = open.view()?;
        let mut entries = Vec::new();
        let mut sub_agents = Vec::new();
        if next > last {
            match scripts::sub_agents_without_old_scripts(&view, thread, now()) {
                Ok(found) => sub_agents = found,
                Err(e) => skipped(thread, "the sub-agents", e),
            }
        } else {
            let end = last.min(next + PAGE - 1);
            self.old_scripts.place = Some(Place {
                thread,
                next: end + 1,
                last,
            });
            entries = scripts::without_old_scripts(&view, thread, next..=end, now())
                .unwrap_or_else(|_| {
                    let each = (next..=end).filter_map(|at| {
                        scripts::without_old_scripts(&view, thread, at..=at, now())
                            .inspect_err(|e| skipped(thread, &format!("entry {at}"), e))
                            .ok()
                    });
                    each.flatten().collect()
                });
        }
        if let Some(save) = scripts::save_of(&view, thread, entries, sub_agents)? {
            let written = conversation::write(open, &save);
            self.upkeep.wrote(open.tally.take());
            self.upkeep.forget_soon();
            written?;
        }
        Ok(())
    }
}
