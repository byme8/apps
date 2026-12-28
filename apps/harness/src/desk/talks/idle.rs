use std::time::Duration;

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
        !self.is_open(thread) && self.talks.get(&thread).is_some_and(rests)
    }

    pub(in crate::desk) fn tend(&mut self, thread: ThreadId) {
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
            self.with_thread(thread, Talk::close);
            self.drop_closed();
        }
    }
}
