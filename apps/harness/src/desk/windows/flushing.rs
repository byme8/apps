use std::time::Duration;

use crate::desk::asking::removing::Agreed;
use crate::desk::starting::StartAt;
use crate::desk::timers::Purpose;
use crate::desk::{Desk, WindowName};
use crate::instance::Asked;
use crate::thread::ThreadId;

pub const LONGEST_FLUSH: Duration = Duration::from_millis(250);

pub enum Next {
    Draft(StartAt),
    Start(Asked),
    Remove(Agreed),
    Sweep(Vec<ThreadId>),
    Quit,
}

pub struct Flushing {
    number: u32,
    then: Vec<Next>,
    later: Vec<Next>,
}

fn is_quit(next: &Next) -> bool {
    matches!(next, Next::Quit)
}

fn quit_last(mut then: Vec<Next>) -> Vec<Next> {
    then.sort_by_key(is_quit);
    then
}

impl Desk {
    pub(in crate::desk) fn flush(&mut self, name: WindowName, next: Next) {
        let Some(window) = self.window_mut(name) else {
            return;
        };
        match &mut window.flushing {
            Some(flushing) => flushing.later.push(next),
            None => self.start_flush(name, vec![next]),
        }
    }

    fn start_flush(&mut self, name: WindowName, then: Vec<Next>) {
        self.show();
        let number = self.count();
        let Some(window) = self.window_mut(name) else {
            return;
        };
        window.flushing = Some(Flushing {
            number,
            then: quit_last(then),
            later: Vec::new(),
        });
        let outlet = window.outlet.as_mut();
        if outlet.is_some_and(|outlet| outlet.flush(number)) {
            self.timers.set(Purpose::Flushed(name), LONGEST_FLUSH);
        } else {
            self.end_flush(name, true);
        }
    }

    pub(in crate::desk) fn flushed(&mut self, name: WindowName, number: u32) {
        self.window_answers(number);
        let flushing = self.window(name).and_then(|w| w.flushing.as_ref());
        if flushing.is_some_and(|flushing| flushing.number == number) {
            self.end_flush(name, true);
        }
    }

    pub(in crate::desk) fn flush_unanswered(&mut self, name: WindowName) {
        self.end_flush(name, false);
    }

    fn end_flush(&mut self, name: WindowName, is_answered: bool) {
        self.timers.clear(Purpose::Flushed(name));
        let window = self.window_mut(name);
        let Some(flushing) = window.and_then(|window| window.flushing.take()) else {
            return;
        };
        let Flushing {
            then, mut later, ..
        } = flushing;
        for next in then {
            if is_quit(&next) && !later.is_empty() {
                later.push(next);
            } else {
                self.go_on(name, next, is_answered);
            }
        }
        if later.is_empty() || self.leaving.is_some() {
            return;
        }
        let window = self.window_mut(name);
        match window.and_then(|window| window.flushing.as_mut()) {
            Some(flushing) => {
                let then = std::mem::take(&mut flushing.then);
                flushing.then = quit_last(then.into_iter().chain(later).collect());
            }
            None => self.start_flush(name, later),
        }
    }

    fn go_on(&mut self, name: WindowName, next: Next, is_answered: bool) {
        if self.leaving.is_some() {
            return;
        }
        match next {
            Next::Draft(at) => self.start_at(name, &at),
            Next::Start(asked) if !self.is_about_to_quit() => self.start_for(name, &asked),
            Next::Start(_) => {}
            Next::Remove(agreed) => self.remove_agreed(name, agreed),
            Next::Sweep(blank) => {
                if is_answered {
                    self.sweep(&blank);
                }
            }
            Next::Quit => self.ask_to_quit(),
        }
    }

    pub(super) fn do_not_sweep(&mut self, thread: ThreadId) {
        let flushing = self.windows.iter_mut().filter_map(|w| w.flushing.as_mut());
        for flushing in flushing {
            for next in flushing.then.iter_mut().chain(&mut flushing.later) {
                if let Next::Sweep(blank) = next {
                    blank.retain(|named| *named != thread);
                }
            }
        }
    }
}
