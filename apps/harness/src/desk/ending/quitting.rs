use std::collections::BTreeSet;
use std::time::Duration;

use super::question::Asked;
use crate::desk::asking::DialogKind;
use crate::desk::talk::Talk;
use crate::desk::timers::Purpose;
use crate::desk::windows::Next;
use crate::desk::{Desk, QuitBy, WindowName};
use crate::list::words::{self, Named};
use crate::thread::ThreadId;

const LONGEST_UNLISTED: Duration = Duration::from_secs(2);

pub struct Quitting {
    pub(super) by: QuitBy,
    pub(super) asked: Option<Asked>,
}

impl Desk {
    pub(in crate::desk) fn quit(&mut self, by: QuitBy) {
        if self.is_leaving_by(by) {
            return;
        }
        match &mut self.quitting {
            Some(quitting) => {
                quitting.by = quitting.by.max(by);
                if quitting.asked.is_some() {
                    self.host.come_forward(WindowName::Main);
                }
                self.limit_native_question();
            }
            None => {
                self.quitting = Some(Quitting { by, asked: None });
                if self.store.is_listed() {
                    self.quit_when_typed();
                } else {
                    self.timers.set(Purpose::QuitUnlisted, LONGEST_UNLISTED);
                }
            }
        }
    }

    pub(in crate::desk) fn quit_when_typed(&mut self) {
        self.timers.clear(Purpose::QuitUnlisted);
        self.flush(WindowName::Main, Next::Quit);
    }

    pub(in crate::desk) fn ask_to_quit(&mut self) {
        if self.asks_about_notes() {
            self.refuse_quit();
            self.host.come_forward(WindowName::Main);
            return;
        }
        let busy = self.talks.values().filter(|talk| talk.thread.is_busy());
        let busy: BTreeSet<ThreadId> = busy
            .map(Talk::id)
            .chain(self.background.working())
            .collect();
        let named = busy
            .into_iter()
            .filter_map(|thread| self.store.thread(thread));
        let named: Vec<Named> = named.map(Named::of).collect();
        if named.is_empty() {
            self.stop_and_quit();
            return;
        }
        self.ask(WindowName::Main, DialogKind::Quit, |number| {
            words::Asked::Quit(named).dialog(number)
        });
        self.host.come_forward(WindowName::Main);
        self.ask_in_window();
    }

    pub(in crate::desk) fn is_about_to_quit(&self) -> bool {
        let quitting = self.quitting.as_ref();
        quitting.is_some_and(|quitting| quitting.asked.is_none())
    }

    pub(in crate::desk) fn refuse_quit(&mut self) {
        self.timers.clear(Purpose::QuitQuestion);
        self.quitting = None;
        self.host.refuse_quit();
    }

    pub(in crate::desk) fn stop_and_quit(&mut self) {
        self.timers.clear(Purpose::QuitQuestion);
        let by = self.quitting.take().map_or(QuitBy::User, |q| q.by);
        self.start_leaving(Some(by), None);
    }
}
