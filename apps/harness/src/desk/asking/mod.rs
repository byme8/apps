pub mod notes;
pub mod removing;

use super::around::switching::Switch;
use super::together::Question;
use super::{Desk, WindowName};
use crate::link::intent::Decision;
use crate::link::threads::Dialog;
use crate::list::model::{first_line, title_of};
use crate::list::words::{checked_name, name_dialog};
use crate::store::record::Record;
use crate::thread::ThreadId;
use removing::Agreed;

pub struct Asking {
    pub number: u32,
    pub what: DialogKind,
    pub dialog: Dialog,
}

pub enum DialogKind {
    Remove(Agreed),
    Name { thread: ThreadId, before: String },
    Quit,
    Together(Question),
    Carry(Switch),
}

impl Asking {
    pub fn is_notes(&self) -> bool {
        matches!(self.what, DialogKind::Together(Question::Notes(_)))
    }
}

fn name_of(record: &Record) -> String {
    let is_named = record.started || record.has_given_title;
    let begun = first_line(&record.unsent.text).filter(|_| !is_named);
    begun.unwrap_or_else(|| title_of(record).to_string())
}

impl Desk {
    pub(super) fn is_asking(&self, name: WindowName) -> bool {
        self.window(name).is_some_and(|w| w.dialog.is_some())
    }

    pub(super) fn ask(
        &mut self,
        name: WindowName,
        what: DialogKind,
        dialog: impl FnOnce(u32) -> Dialog,
    ) {
        if self.is_asking(name) && !matches!(what, DialogKind::Quit) {
            return;
        }
        let number = self.count();
        if let Some(window) = self.window_mut(name) {
            window.dialog = Some(Asking {
                number,
                what,
                dialog: dialog(number),
            });
        }
    }

    pub(super) fn answered(&mut self, name: WindowName, number: u32) -> Option<Asking> {
        let is_meant = |asking: &mut Asking| asking.number == number && !asking.is_notes();
        self.window_mut(name)?.dialog.take_if(is_meant)
    }

    pub(super) fn decided(&mut self, name: WindowName, number: u32, choice: Decision) {
        let Some(asking) = self.answered(name, number) else {
            return;
        };
        match (asking.what, choice) {
            (DialogKind::Quit, Decision::Cancel) => self.refuse_quit(),
            (DialogKind::Together(question), _) => self.decided_together(name, question, choice),
            (DialogKind::Carry(switch), _) => self.decided_carry(switch, choice),
            (_, Decision::Cancel) | (DialogKind::Name { .. }, _) => {}
            (DialogKind::Quit, _) => self.stop_and_quit(),
            (DialogKind::Remove(agreed), Decision::OnlyThis) => {
                self.remove_soon(name, agreed.only_this());
            }
            (DialogKind::Remove(agreed), Decision::Confirm) => self.remove_soon(name, agreed),
        }
    }

    pub(super) fn ask_name(&mut self, name: WindowName, thread: ThreadId) {
        if self.is_asking(name) {
            return;
        }
        self.save_unsent(thread);
        let record = self.store.thread(thread).filter(|record| !record.is_main);
        let Some(before) = record.map(name_of) else {
            return;
        };
        let text = before.clone();
        self.ask(name, DialogKind::Name { thread, before }, |number| {
            name_dialog(number, &text, None)
        });
    }

    pub(super) fn named(&mut self, name: WindowName, number: u32, typed: &str) {
        let Some(asking) = self.answered(name, number) else {
            return;
        };
        if matches!(asking.what, DialogKind::Together(_)) {
            self.named_together(name, asking, typed);
            return;
        }
        let DialogKind::Name { thread, before } = &asking.what else {
            self.put_back(name, asking);
            return;
        };
        match checked_name(typed, before) {
            Ok(title) => self.write_down(*thread, |record| {
                record.title = Some(title);
                record.has_given_title = true;
            }),
            Err(problem) => {
                let dialog = name_dialog(number, typed, Some(problem));
                self.put_back(name, Asking { dialog, ..asking });
            }
        }
    }

    pub(super) fn put_back(&mut self, name: WindowName, asking: Asking) {
        if let Some(window) = self.window_mut(name) {
            window.dialog = Some(asking);
        }
    }
}
