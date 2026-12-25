use gpui::{Context, Entity, Focusable, Window};

use super::composer::queue_list::{Allowed, QueueEvent, QueueList};
use super::{Pane, PaneEvent};

impl Pane {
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
            QueueEvent::SteerNow(at) => self.steer_now(*at, cx),
            QueueEvent::Remove(at) => {
                if let Some(message) = self.thread.remove_queued(*at) {
                    Self::discard_images(message.images, cx);
                }
            }
            QueueEvent::SendNext => {
                if self.can_send_next() {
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
        self.composer
            .queue_list()
            .update(cx, |list, cx| list.show(thread.queue(), allowed, cx))
    }

    fn steer_now(&mut self, at: usize, cx: &mut Context<Self>) {
        let queued = self.thread.queue().messages().nth(at);
        let is_refused = queued.is_some_and(|message| self.refuses_pictures(&message.images));
        if is_refused || !self.thread.can_steer() {
            return;
        }
        if let Some(message) = self.thread.remove_queued(at) {
            self.steer(message, cx);
        }
    }
}
