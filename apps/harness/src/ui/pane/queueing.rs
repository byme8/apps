use gpui::{Context, Entity, Focusable, Window};

use super::composer::queue_list::{Allowed, QueueEvent, QueueList};
use super::{Pane, PaneEvent};
use crate::thread::message::Message;
use crate::thread::state::State;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Fate {
    Starts,
    Steered { is_asked: bool },
    Later,
    Held,
    Halted,
    Failed,
    Unreadable,
    Unknown,
}

impl Pane {
    pub fn fate(&self) -> Fate {
        let thread = &self.thread;
        let queue = thread.queue();
        let has_unsettled = thread.unsettled().next().is_some();
        let has_other_work = thread.in_turn() || thread.is_held() || has_unsettled;
        if self.halted {
            Fate::Halted
        } else if self.copy.is_unreadable() {
            Fate::Unreadable
        } else if matches!(thread.state(), State::Failed(_)) {
            Fate::Failed
        } else if queue.is_held() || thread.is_stopping() && has_unsettled {
            Fate::Held
        } else if thread.can_steer() {
            let is_asked = !thread.permissions().is_empty() || !thread.questions().is_empty();
            Fate::Steered { is_asked }
        } else if has_other_work || queue.messages().next().is_some() {
            Fate::Later
        } else {
            Fate::Starts
        }
    }

    pub fn take_in(&mut self, message: Message, fate: Fate, cx: &mut Context<Self>) {
        let queue = self.thread.queue_mut();
        match fate {
            Fate::Starts | Fate::Steered { .. } | Fate::Later => queue.push(message),
            Fate::Held | Fate::Halted | Fate::Failed | Fate::Unreadable | Fate::Unknown => {
                queue.push_held(message);
            }
        }
        cx.notify();
    }

    pub fn go_on_with_queue(&mut self, fate: Fate, cx: &mut Context<Self>) {
        match fate {
            Fate::Starts => self.send_waiting(cx),
            Fate::Steered { .. } => {
                if let Some(last) = self.thread.queue().messages().count().checked_sub(1) {
                    self.steer_now(last, cx);
                }
            }
            _ => {}
        }
        self.queue_changed(cx);
    }

    pub(super) fn release_agents(&mut self) {
        let is_halted = self.halted;
        let queue = self.thread.queue_mut();
        let first = queue.messages().next();
        let is_agents = first.is_some_and(|message| message.from.is_some());
        if is_agents && !is_halted && !queue.starts_with_taken() {
            queue.release();
        }
    }

    pub(super) fn queue_heard(
        &mut self,
        list: &Entity<QueueList>,
        event: &QueueEvent,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        match event {
            QueueEvent::Edit(at) => self.thread.queue_mut().edit(*at),
            QueueEvent::Typed(text) => {
                self.thread.queue_mut().type_edit(text);
                self.unsent_changed(cx);
                return;
            }
            QueueEvent::Keep(text) => self.thread.keep_queued(text),
            QueueEvent::Restore => {
                if let Some(read) = self.thread.queue_mut().restore() {
                    Self::discard_images(read.images, cx);
                }
                self.unsent_changed(cx);
            }
            QueueEvent::SteerNow(at) => {
                if self.steer_now(*at, cx) {
                    self.set_halted(false, cx);
                }
            }
            QueueEvent::Remove(at) => {
                if let Some(message) = self.thread.remove_queued(*at) {
                    Self::discard_images(message.images, cx);
                }
            }
            QueueEvent::SendNext => {
                if self.can_send_next() {
                    self.set_halted(false, cx);
                    self.thread.queue_mut().release();
                }
            }
        }
        self.send_waiting(cx);
        self.queue_changed(cx);
        if matches!(event, QueueEvent::Edit(_)) {
            list.update(cx, |list, cx| list.focus(window, cx));
        } else {
            window.focus(&self.focus_handle(cx), cx);
        }
        cx.notify();
    }

    fn can_send_next(&self) -> bool {
        self.copy.is_shown() && self.thread.can_send_next() && self.refusal_of_queue().is_none()
    }

    pub(super) fn send_waiting(&mut self, cx: &mut Context<Self>) {
        if self.thread.can_send_next() && self.refusal_of_queue().is_some() {
            self.thread.queue_mut().hold();
        }
        if self.can_send_next()
            && let Some(message) = self.thread.take_waiting()
        {
            self.submit(message, cx);
        }
    }

    pub(super) fn queue_changed(&self, cx: &mut Context<Self>) {
        if self.show_queue(cx) {
            cx.emit(PaneEvent::UnsentChanged);
        }
    }

    pub(super) fn show_queue(&self, cx: &mut Context<Self>) -> bool {
        let thread = &self.thread;
        let allowed = Allowed {
            has_steering: thread.offers_steering(),
            steer: thread.can_steer(),
            send_next: self.can_send_next(),
            refused: self.refusal_of_queue(),
        };
        self.composer.queue_list().update(cx, |list, cx| {
            list.show(thread.queue(), thread.names(), allowed, cx)
        })
    }

    fn steer_now(&mut self, at: usize, cx: &mut Context<Self>) -> bool {
        let queued = self.thread.queue().messages().nth(at);
        let is_refused = queued.is_some_and(|message| self.refuses_pictures(&message.images));
        if is_refused || !self.thread.can_steer() {
            return false;
        }
        let message = self.thread.remove_queued(at);
        let is_steered = message.is_some();
        if let Some(message) = message {
            self.steer(message, cx);
        }
        is_steered
    }
}
