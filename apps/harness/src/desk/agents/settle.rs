use super::{Caller, MOST_SHOWN, about, done, joined, place, refused, title_of};
use crate::desk::Desk;
use crate::list::model::Mark;
use crate::server::harness_call::Called;
use crate::store::record::Record;
use crate::thread::ThreadId;

const CLOSING: &str = "Harness is closing, so nothing was settled.";
const GONE: &str = "This thread is not in Harness any more, so nothing was settled.";
const WAITS: &str = " It is waiting for the user, who sees that only behind Settled.";

fn is_task(tasks: &[ThreadId]) -> String {
    let named = match tasks {
        [one] => format!("Thread {} is a task", one.0),
        several => format!("Threads {} are tasks", numbers(several)),
    };
    format!(
        "{named}, so nothing was settled. Only the user settles a task, and the main agent when the user asks for it."
    )
}

struct Settling {
    thread: ThreadId,
    with: Vec<ThreadId>,
    active: Vec<ThreadId>,
    stay: usize,
}

fn numbers(threads: &[ThreadId]) -> String {
    let numbers: Vec<String> = threads.iter().map(|thread| thread.0.to_string()).collect();
    match numbers.split_last() {
        Some((last, before)) if (1..MOST_SHOWN).contains(&before.len()) => {
            format!("{} and {last}", joined(before))
        }
        _ => joined(&numbers),
    }
}

fn unsaid(thread: ThreadId, below: &[ThreadId]) -> String {
    let (count, them) = match below.len() {
        1 => ("1 thread".to_string(), "it"),
        count => (format!("{count} threads"), "them"),
    };
    format!(
        "Thread {} has {count} below it, {}, so nothing was settled. Call again with below: true to settle {them} too, or false to settle only this one.",
        thread.0,
        numbers(below)
    )
}

fn told(settling: &Settling, is_own: bool, mark: Mark) -> String {
    let with = match settling.with.len() {
        0 => None,
        1 => Some("the thread below it".to_string()),
        count => Some(format!("the {count} threads below it")),
    };
    let mut told = match (with, is_own) {
        (None, false) => {
            "It is out of the list and kept behind Settled. A message brings it back.".to_string()
        }
        (Some(with), false) => format!(
            "It and {with} are out of the list and kept behind Settled. A message brings back the one it goes to."
        ),
        (None, true) => "This thread is out of the list and kept behind Settled, also when your turn ends. A message brings it back.".to_string(),
        (Some(with), true) => format!(
            "This thread and {with} are out of the list and kept behind Settled, also when your turn ends. A message brings back the one it goes to."
        ),
    };
    match settling.stay {
        0 => {}
        1 => told.push_str(" The thread below it stays in the list."),
        count => told.push_str(&format!(" The {count} threads below it stay in the list.")),
    }
    match settling.active.as_slice() {
        [] => {}
        [one] => told.push_str(&format!(
            " Thread {} below it is working or waits for an answer, so it stays in the list.",
            one.0
        )),
        several => told.push_str(&format!(
            " Threads {} below it are working or wait for an answer, so they stay in the list.",
            numbers(several)
        )),
    }
    if mark == Mark::Held {
        told.push_str(WAITS);
    }
    told
}

impl Desk {
    fn settleable(
        &self,
        from: ThreadId,
        thread: ThreadId,
        below: Option<bool>,
    ) -> Result<(Settling, &Record), String> {
        if self.leaving.is_some() {
            return Err(CLOSING.to_string());
        }
        let caller = self.store.thread(from).ok_or(GONE)?;
        let number = thread.0;
        let target = self.store.thread(thread).ok_or_else(|| {
            format!(
                "There is no thread {number}, so nothing was settled. list_threads shows all of them."
            )
        })?;
        if target.is_main {
            return Err(place::is_main(thread, "so nothing was settled"));
        }
        if !target.started {
            return Err(format!(
                "Thread {number} has not been started yet, so nothing was settled."
            ));
        }
        let is_open_task = |id: &ThreadId| {
            let record = self.store.thread(*id);
            record.is_some_and(|record| record.task.is_some() && !record.aside)
        };
        if !caller.is_main && is_open_task(&thread) {
            return Err(is_task(&[thread]));
        }
        let mark = self.mark_now(thread);
        let is_own_work = thread == from && mark == Mark::Working;
        if mark.is_active() && !is_own_work && !target.aside {
            return Err(format!(
                "Thread {number} is working or waits for an answer of the user, so nothing was settled. It can be settled when it has finished."
            ));
        }
        let listed = self.store.saved().listed_below(thread).into_iter();
        let (active, resting): (Vec<_>, Vec<_>) = listed.partition(|id| self.is_active(*id));
        let (with, active, stay) = match below {
            None if !resting.is_empty() => return Err(unsaid(thread, &resting)),
            Some(false) => (Vec::new(), Vec::new(), active.len() + resting.len()),
            _ => (resting, active, 0),
        };
        let tasks: Vec<ThreadId> = with.iter().copied().filter(is_open_task).collect();
        if !caller.is_main && !tasks.is_empty() {
            return Err(is_task(&tasks));
        }
        let settling = Settling {
            thread,
            with,
            active,
            stay,
        };
        Ok((settling, target))
    }

    pub(super) fn settle_called(
        &mut self,
        caller: Caller,
        thread: Option<ThreadId>,
        below: Option<bool>,
    ) {
        let thread = thread.unwrap_or(caller.thread);
        let (settling, target) = match self.settleable(caller.thread, thread, below) {
            Ok(settleable) => settleable,
            Err(why) => return self.answer_call(caller, refused(why)),
        };
        if target.aside && settling.with.is_empty() {
            let title = title_of(target);
            let text = format!(
                "Thread {} \u{201C}{title}\u{201D} is settled already.",
                thread.0
            );
            return self.answer_call(caller, done(text));
        }
        let is_own = thread == caller.thread;
        let mark = self.mark_now(thread);
        let called = Called {
            about: (!is_own).then(|| about(target)),
            ..done(told(&settling, is_own, mark))
        };
        let mut threads = settling.with;
        threads.push(settling.thread);
        self.regroup(|saved| saved.settle(&threads));
        self.answer_call(caller, called);
    }
}
