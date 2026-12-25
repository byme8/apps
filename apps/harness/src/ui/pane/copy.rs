use std::time::Duration;

use gpui::{App, Context, Task};

use super::{Pane, PaneEvent};
use crate::store::conversation::Save;
use crate::store::database::Conversations;
use crate::thread::message::Message;
use crate::thread::state::State;
use crate::thread::transcript::kept::Kept;

const HOLD: Duration = Duration::from_secs(1);
const STOPPED: &str = "Harness has stopped reading conversations.";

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
    saving: Option<Task<()>>,
}

impl OwnCopy {
    pub fn new(conversations: Conversations) -> Self {
        Self {
            conversations,
            state: Copy::Reading,
            wakes: false,
            sends: false,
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

    pub fn send_when_read(&mut self) {
        self.sends = true;
    }
}

impl Pane {
    pub(super) fn read_copy(&mut self, cx: &mut Context<Self>) {
        self.copy.state = Copy::Reading;
        let conversations = &self.copy.conversations;
        let reading = conversations.read(self.thread.id, self.thread.harness(), &self.folder);
        cx.spawn(async move |pane, cx| {
            let kept = reading.recv_async().await;
            let kept = kept.unwrap_or_else(|_| Err(STOPPED.to_string()));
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
    }

    fn holds(&self, message: &Message, cx: &Context<Self>) -> bool {
        let is_queued = self.thread.queue().messages().any(|held| held == message);
        is_queued || self.composer.holds(message, cx)
    }

    #[cfg(test)]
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
        let (collected, sessions, topics) = self.thread.collect();
        let gives_back = !collected.withdrawn.is_empty();
        self.copy.conversations.save(Save {
            thread: self.thread.id,
            harness: self.thread.harness().to_string(),
            folder: self.folder.clone(),
            unsent: gives_back.then(|| self.unsent(cx)),
            collected,
            sessions,
            topics,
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
