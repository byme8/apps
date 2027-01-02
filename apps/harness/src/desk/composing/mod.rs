mod agents;
mod dropping;
mod intake;
mod new_task;

use crate::desk::around::switching::Switch;
use crate::desk::windows::Window;
use crate::desk::{Desk, WindowName};
use crate::link::compose::message_box::BoxAct;
use crate::link::outlet::composing::Composing;
use crate::thread::ThreadId;
use dropping::Dragged;

#[derive(Default)]
pub struct InWindow {
    dragged: Option<Dragged>,
    pub choosing: Option<Choosing>,
    new_task: Option<ThreadId>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Choosing {
    Sidebar,
    Draft(ThreadId),
}

impl Desk {
    pub(in crate::desk) fn intend_compose(&mut self, name: WindowName, to: ThreadId, act: BoxAct) {
        match act {
            BoxAct::PasteFiles => self.paste_files(to),
            BoxAct::TakeDrop { drag } => self.take_drop(name, to, drag),
            BoxAct::PickSendMode { mode } => self.pick_send_mode(to, mode),
            BoxAct::PickAgent { agent, model } => {
                self.pick_agent(name, Switch::new(to, &agent, model));
            }
            BoxAct::MoveDraft { folder } => self.move_draft(name, to, folder),
            act => {
                let is_leaving = self.leaving.is_some();
                if let Some(talk) = self.opened(to) {
                    if let BoxAct::TypeEdit { key, .. } = &act
                        && is_leaving
                    {
                        talk.open_edit(*key);
                    }
                    talk.compose(act);
                    if !is_leaving {
                        talk.send_parked();
                    }
                }
            }
        }
    }

    pub(in crate::desk) fn composing_of(&self, window: &Window) -> Composing {
        let talk = window.thread().and_then(|thread| self.talks.get(&thread));
        let Some(talk) = talk else {
            return Composing {
                drag: self.drag_in(window),
                new_task: self.new_task_of(window),
                ..Composing::default()
            };
        };
        Composing {
            message_box: talk.message_box(),
            options: talk.options(),
            commands: talk.commands(),
            found: talk.found_files(),
            drag: self.drag_in(window),
            new_task: self.new_task_of(window),
        }
    }

    pub(in crate::desk) fn box_left(&mut self, _: WindowName, left: Option<ThreadId>) {
        let Some(left) = left.filter(|left| !self.has_box(*left)) else {
            return;
        };
        self.with_thread(left, |talk| {
            talk.let_go_inserts();
            talk.forget_search();
        });
    }

    pub(in crate::desk) fn box_shown_again(&mut self, name: WindowName) {
        if name != WindowName::Main {
            return;
        }
        if let Some(window) = self.window_mut(name) {
            window.composing.dragged = None;
        }
        self.leave_new_task(name);
        let is_leaving = self.leaving.is_some();
        self.with_each_talk(|talk| {
            talk.let_go_uploads();
            talk.let_go_inserts();
            talk.forget_search();
            if !is_leaving {
                talk.send_parked();
            }
        });
    }
}
