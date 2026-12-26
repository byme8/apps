use gpui::{Context, Window};

use super::{Caller, MOST_SHOWN, about, done, joined, refused, title_of};
use crate::server::harness_call::Called;
use crate::store::record::Record;
use crate::thread::ThreadId;
use crate::ui::shell::Shell;
use crate::ui::sidebar::model::Mark;

const CLOSING: &str = "Harness is closing, so nothing was settled.";
const GONE: &str = "This thread is not in Harness any more, so nothing was settled.";
const WORKS: &str = " It is still working; settling does not stop it.";
const WAITS: &str = " It is waiting for the user, who sees that only behind Settled.";

struct Settling {
    thread: ThreadId,
    with: Vec<ThreadId>,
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
    match mark {
        Mark::Working if !is_own => told.push_str(WORKS),
        Mark::Held | Mark::Asking | Mark::Waiting => told.push_str(WAITS),
        _ => {}
    }
    told
}

impl Shell {
    fn settleable(
        &self,
        from: ThreadId,
        thread: ThreadId,
        below: Option<bool>,
    ) -> Result<(Settling, &Record), String> {
        if self.leaving.is_some() {
            return Err(CLOSING.to_string());
        }
        self.store.thread(from).ok_or(GONE)?;
        let number = thread.0;
        let target = self.store.thread(thread).ok_or_else(|| {
            format!(
                "There is no thread {number}, so nothing was settled. list_threads shows all of them."
            )
        })?;
        if !target.started {
            return Err(format!(
                "Thread {number} has not been started yet, so nothing was settled."
            ));
        }
        let listed = self.store.saved().listed_below(thread);
        let (with, stay) = match below {
            None if !listed.is_empty() => return Err(unsaid(thread, &listed)),
            Some(true) => (listed, 0),
            _ => (Vec::new(), listed.len()),
        };
        Ok((Settling { thread, with, stay }, target))
    }

    pub(super) fn settle_called(
        &mut self,
        caller: Caller,
        thread: Option<ThreadId>,
        below: Option<bool>,
        window: &mut Window,
        cx: &mut Context<Self>,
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
        let mark = self.marks(cx).get(&thread).copied().unwrap_or(Mark::None);
        let called = Called {
            about: (!is_own).then(|| about(target)),
            ..done(told(&settling, is_own, mark))
        };
        let mut threads = settling.with;
        threads.push(settling.thread);
        self.regroup(cx, |saved| saved.settle(&threads));
        self.answer_call(caller, called);
        if self.has_focus_in_sidebar(window, cx) {
            self.leave_empty_sidebar(window, cx);
        }
    }
}
