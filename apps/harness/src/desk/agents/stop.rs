use super::{Caller, about, done, place, refused, title_of};
use crate::desk::Desk;
use crate::desk::talk::Stopped;
use crate::server::harness_call::Called;
use crate::store::record::Record;
use crate::thread::ThreadId;
use crate::thread::ending::{Course, End, cut, stopped_by};

const CLOSING: &str = "Harness is closing, so nothing was stopped.";
const GONE: &str = "This thread is not in Harness any more, so nothing was stopped.";
const ITSELF: &str = "That is this thread, so nothing was stopped. End your turn instead.";
const TOLD: &str = "It was told to stop. A message starts it again.";
const WAITING: &str = "It was told to stop. What waits there is held until the user sends it, and so is any later message.";
const HALTED: &str = "It was told to stop. The user has pressed Stop there as well, so messages to it wait for the user.";

const BEHIND: &str = "It waited for its work in the background, which goes on; the thread counts as stopped. A message starts it again.";

fn answer(target: &Record, stopped: Stopped) -> Called {
    let number = target.id.0;
    let title = title_of(target);
    let (text, has_stopped) = match stopped {
        Stopped::Told { has_waiting: false } => (TOLD.to_string(), true),
        Stopped::Told { has_waiting: true } => (WAITING.to_string(), true),
        Stopped::Halted => (HALTED.to_string(), true),
        Stopped::Nothing => (
            format!("Thread {number} “{title}” is not working, so there was nothing to stop."),
            false,
        ),
        Stopped::Failed => (
            format!("Thread {number} “{title}” has failed, so there was nothing to stop."),
            false,
        ),
    };
    Called {
        text,
        failed: false,
        about: has_stopped.then(|| about(target)),
        files: Vec::new(),
    }
}

impl Desk {
    fn stoppable(&self, from: ThreadId, to: ThreadId) -> Result<(String, &Record), String> {
        if self.leaving.is_some() {
            return Err(CLOSING.to_string());
        }
        let caller = self.store.thread(from).ok_or(GONE)?;
        if from == to {
            return Err(ITSELF.to_string());
        }
        let number = to.0;
        let target = self.store.thread(to).ok_or_else(|| {
            format!(
                "There is no thread {number}, so nothing was stopped. list_threads shows all of them."
            )
        })?;
        if target.is_main {
            return Err(place::is_main(to, "so nothing was stopped"));
        }
        if !target.started {
            return Err(format!(
                "Thread {number} has not been started yet, so nothing was stopped."
            ));
        }
        Ok((title_of(caller), target))
    }

    pub(super) fn stop_called(&mut self, caller: Caller, to: ThreadId) {
        let (by, target) = match self.stoppable(caller.thread, to) {
            Ok(stoppable) => stoppable,
            Err(why) => return self.answer_call(caller, refused(why)),
        };
        let target = target.clone();
        let is_known = !self.is_unknown(&target);
        let talk = self.talk_mut(to).filter(|_| is_known);
        let stopped = talk.map_or(Stopped::Nothing, |talk| talk.stop_by_agent(&by));
        if matches!(stopped, Stopped::Nothing) && self.reports.keeps(to) {
            self.turned(to, Course::Ended(End::Stopped(cut(&stopped_by(&by)))));
            self.tend(to);
            let called = Called {
                about: Some(about(&target)),
                ..done(BEHIND.to_string())
            };
            return self.answer_call(caller, called);
        }
        self.answer_call(caller, answer(&target, stopped));
    }
}
