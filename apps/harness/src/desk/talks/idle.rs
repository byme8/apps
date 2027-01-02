use std::time::{Duration, SystemTime};

use crate::desk::Desk;
use crate::desk::talk::Talk;
use crate::desk::timers::Purpose;
use crate::thread::ThreadId;
use crate::thread::state::State;

const IDLE_SECONDS: &str = "HARNESS_IDLE_SECONDS";
const HALF_AN_HOUR: Duration = Duration::from_secs(30 * 60);

pub fn limit() -> Duration {
    let chosen = std::env::var(IDLE_SECONDS).ok();
    let seconds = chosen.and_then(|seconds| seconds.trim().parse().ok());
    seconds.map_or(HALF_AN_HOUR, Duration::from_secs)
}

impl Desk {
    fn is_idle(&self, thread: ThreadId) -> bool {
        let rests = |talk: &Talk| *talk.thread.state() == State::Idle && !talk.thread.is_busy();
        let is_resting = self.talks.get(&thread).is_some_and(rests);
        let is_resting = is_resting && !self.reports.keeps(thread);
        let is_read = self.has_box(thread) || self.is_read_by_guest(thread);
        is_resting && !is_read && self.until_compaction(thread).is_none()
    }

    fn until_compaction(&self, thread: ThreadId) -> Option<Duration> {
        let is_settled = self.store.thread(thread)?.is_settled();
        let due = self.talks.get(&thread)?.thread.compaction_due()?;
        let wait = due.duration_since(SystemTime::now());
        (!is_settled && self.leaving.is_none()).then(|| wait.unwrap_or_default())
    }

    fn tend_compaction(&mut self, thread: ThreadId) {
        let purpose = Purpose::Compact(thread);
        if let Some(wait) = self.until_compaction(thread) {
            self.timers.set_once(purpose, wait);
        } else {
            self.timers.clear(purpose);
        }
    }

    pub(in crate::desk) fn compact_resting(&mut self, thread: ThreadId) {
        if self.until_compaction(thread).is_some() {
            self.with_thread(thread, Talk::compact_at_rest);
        }
    }

    pub(in crate::desk) fn tend(&mut self, thread: ThreadId) {
        self.tend_compaction(thread);
        let purpose = Purpose::Idle(thread);
        if self.is_idle(thread) {
            self.timers.set_once(purpose, self.idle_after);
        } else {
            self.timers.clear(purpose);
        }
    }

    pub(in crate::desk) fn tend_anew(&mut self, thread: ThreadId) {
        self.timers.clear(Purpose::Idle(thread));
        self.tend(thread);
    }

    pub(in crate::desk) fn close_idle(&mut self, thread: ThreadId) {
        if self.is_idle(thread) {
            let ended = self.background.tasks_of(thread);
            self.with_thread(thread, |talk| {
                talk.thread.note_ended(&ended);
                talk.close();
            });
            self.drop_closed();
        }
    }
}
