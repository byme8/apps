use std::time::Duration;

use gpui::{App, Context, Task};

use super::{Pane, PaneEvent};
use crate::store::conversation::Save;
use crate::store::database::{Conversations, STOPPED_READING};
use crate::thread::message::Message;
use crate::thread::state::State;
use crate::thread::transcript::kept::Kept;

const HOLD: Duration = Duration::from_secs(1);

pub enum Copy {
    Reading,
    Shown,
    Unreadable(String),
}

pub struct OwnCopy {
    conversations: Conversations,
    pub(super) state: Copy,
    wakes: bool,
    sends: bool,
    leaves_queue: bool,
    saving: Option<Task<()>>,
}

impl OwnCopy {
    pub fn new(conversations: Conversations) -> Self {
        Self {
            conversations,
            state: Copy::Reading,
            wakes: false,
            sends: false,
            leaves_queue: false,
            saving: None,
        }
    }

    pub fn conversations(&self) -> &Conversations {
        &self.conversations
    }

    pub fn is_reading(&self) -> bool {
        matches!(self.state, Copy::Reading)
    }

    pub fn is_shown(&self) -> bool {
        matches!(self.state, Copy::Shown)
    }

    pub fn is_unreadable(&self) -> bool {
        matches!(self.state, Copy::Unreadable(_))
    }

    pub fn send_when_read(&mut self) {
        self.sends = true;
    }

    pub fn save_queue_too(&mut self) {
        self.leaves_queue = true;
    }
}

impl Pane {
    pub(super) fn read_again(&mut self, cx: &mut Context<Self>) {
        self.release_agents();
        self.read_copy(cx);
    }

    pub(super) fn read_copy(&mut self, cx: &mut Context<Self>) {
        self.copy.state = Copy::Reading;
        let conversations = &self.copy.conversations;
        let reading = conversations.read(self.thread.id, self.thread.harness(), &self.folder);
        cx.spawn(async move |pane, cx| {
            let kept = reading.recv_async().await;
            let kept = kept.unwrap_or_else(|_| Err(STOPPED_READING.to_string()));
            let _ = pane.update(cx, |pane, cx| pane.show_copy(kept, cx));
        })
        .detach();
        cx.notify();
    }

    fn show_copy(&mut self, kept: Result<Kept, String>, cx: &mut Context<Self>) {
        let wakes = std::mem::take(&mut self.copy.wakes);
        let sends = std::mem::take(&mut self.copy.sends);
        cx.notify();
        let kept = match kept {
            Ok(kept) => kept,
            Err(error) => {
                self.copy.state = Copy::Unreadable(error);
                self.thread.queue_mut().hold();
                self.unsent_changed(cx);
                return;
            }
        };
        self.copy.state = Copy::Shown;
        for message in self.thread.show(kept).into_iter().rev() {
            if !self.holds(&message, cx) {
                self.give_back(message, cx);
            }
        }
        cx.emit(PaneEvent::Shown);
        if sends {
            self.send(cx);
        }
        if wakes {
            self.wake(cx);
        }
        self.send_waiting(cx);
    }

    fn holds(&self, message: &Message, cx: &Context<Self>) -> bool {
        let is_queued = self.thread.queue().messages().any(|held| held == message);
        is_queued || message.from.is_none() && self.composer.holds(message, cx)
    }

    pub fn is_reading(&self) -> bool {
        self.copy.is_reading()
    }

    pub fn takes_message(&self) -> bool {
        self.copy.is_shown() && self.thread.can_send()
    }

    pub fn wake(&mut self, cx: &mut Context<Self>) {
        if self.copy.is_reading() {
            self.copy.wakes = true;
            return;
        }
        let sleeps = *self.thread.state() == State::Closed;
        if self.copy.is_shown() && sleeps && self.thread.opening() {
            self.asked = false;
            cx.emit(PaneEvent::Woken);
            cx.notify();
        }
    }

    pub fn save(&mut self, cx: &App) {
        self.copy.saving = None;
        if !self.copy.is_shown() || !self.thread.has_unsaved() {
            return;
        }
        let unsaved = self.thread.collect();
        let leaves_queue = std::mem::take(&mut self.copy.leaves_queue);
        let has_new_unsent = leaves_queue || !unsaved.collected.withdrawn.is_empty();
        self.copy.conversations.save(Save {
            thread: self.thread.id,
            harness: self.thread.harness().to_string(),
            folder: self.folder.clone(),
            unsent: has_new_unsent.then(|| self.unsent(cx)),
            collected: unsaved.collected,
            sessions: unsaved.sessions,
            topics: unsaved.topics,
            sub_agents: unsaved.sub_agents,
        });
    }

    pub(super) fn save_soon(&mut self, cx: &mut Context<Self>) {
        let has_unsaved = self.copy.is_shown() && self.thread.has_unsaved();
        if !has_unsaved || self.copy.saving.is_some() {
            return;
        }
        self.copy.saving = Some(cx.spawn(async move |pane, cx| {
            cx.background_executor().timer(HOLD).await;
            let _ = pane.update(cx, |pane, cx| pane.save(cx));
        }));
    }
}
