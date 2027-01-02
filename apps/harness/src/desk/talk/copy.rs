use super::{Talk, Told};
use crate::desk::{Note, aside};
use crate::store::conversation::Save;
use crate::store::database::STOPPED_READING;
use crate::thread::message::Message;
use crate::thread::state::State;
use crate::thread::transcript::kept::Kept;

#[derive(Default)]
enum Reading {
    #[default]
    UnderWay,
    Shown,
    Failed(String),
}

#[derive(Default)]
pub struct Copy {
    reading: Reading,
    wakes: bool,
    leaves_queue: bool,
    has_other_offer: bool,
}

impl Copy {
    pub fn is_reading(&self) -> bool {
        matches!(self.reading, Reading::UnderWay)
    }

    pub fn is_shown(&self) -> bool {
        matches!(self.reading, Reading::Shown)
    }

    pub fn problem(&self) -> Option<&str> {
        match &self.reading {
            Reading::Failed(problem) => Some(problem),
            Reading::UnderWay | Reading::Shown => None,
        }
    }

    pub fn leave_out_offer(&mut self) {
        self.has_other_offer = self.is_reading();
    }

    pub fn save_queue_too(&mut self) {
        self.leaves_queue = true;
    }
}

impl Talk {
    pub fn is_read(&self) -> bool {
        self.copy.is_shown()
    }

    pub fn unreadable(&self) -> Option<&str> {
        self.copy.problem()
    }

    pub(super) fn read_copy(&mut self) {
        self.copy.reading = Reading::UnderWay;
        let reading = self
            .conversations
            .read(self.thread.id, self.thread.harness(), &self.folder);
        let (thread, inbox) = (self.thread.id, self.inbox.clone());
        aside("harness-copy", move || {
            let kept = reading.recv();
            let kept = kept.unwrap_or_else(|_| Err(STOPPED_READING.to_string()));
            let kept = Box::new(kept);
            let _ = inbox.send(Note::Kept { thread, kept });
        });
    }

    pub fn show_copy(&mut self, kept: Result<Kept, String>) {
        if !self.copy.is_reading() {
            return;
        }
        let wakes = std::mem::take(&mut self.copy.wakes);
        let has_other_offer = std::mem::take(&mut self.copy.has_other_offer);
        let kept = match kept {
            Ok(kept) if has_other_offer => Kept {
                offer: None,
                ..kept
            },
            Ok(kept) => kept,
            Err(error) => {
                let has_to_send = self.has_to_send();
                self.copy.reading = Reading::Failed(error);
                if has_to_send {
                    self.thread.fail_turn();
                }
                self.take_back_go();
                self.thread.queue_mut().hold();
                self.return_parked(None);
                return;
            }
        };
        self.copy.reading = Reading::Shown;
        for message in self.thread.show(kept).into_iter().rev() {
            if !self.holds(&message) {
                self.give_back(message);
            }
        }
        self.tell(Told::Shown);
        self.send_parked();
        if wakes {
            self.wake();
        }
        self.send_waiting();
    }

    fn holds(&self, message: &Message) -> bool {
        let is_queued = self.thread.queue().messages().any(|held| held.is_same(message));
        let is_kept =
            |file| self.in_box.kept().contains(file) || self.parked.images().any(|f| f == file);
        let is_in_box = || self.has_cited(message) && message.images.iter().all(is_kept);
        is_queued || message.from.is_none() && is_in_box()
    }

    pub fn takes_message(&self) -> bool {
        self.copy.is_shown() && self.thread.can_send()
    }

    pub fn wake(&mut self) {
        if self.is_waiting() || self.is_fork_box {
            return;
        }
        if self.copy.is_reading() {
            self.copy.wakes = true;
            return;
        }
        let sleeps = *self.thread.state() == State::Closed;
        if self.copy.is_shown() && sleeps && self.thread.opening() {
            self.asked = false;
            self.tell(Told::Woken);
        }
    }

    pub fn save(&mut self) {
        if !self.copy.is_shown() || !self.thread.has_unsaved() {
            return;
        }
        let unsaved = self.thread.collect();
        let leaves_queue = std::mem::take(&mut self.copy.leaves_queue);
        let has_new_unsent = leaves_queue || !unsaved.collected.withdrawn.is_empty();
        self.conversations.save(Save {
            thread: self.thread.id,
            harness: self.thread.harness().to_string(),
            folder: self.folder.clone(),
            unsent: has_new_unsent.then(|| self.unsent()),
            collected: unsaved.collected,
            sessions: unsaved.sessions,
            topics: unsaved.topics,
            pins: unsaved.pins,
            sub_agents: unsaved.sub_agents,
        });
    }

    pub(super) fn save_soon(&mut self) {
        if self.copy.is_shown() && self.thread.has_unsaved() {
            self.tell(Told::SaveSoon);
        }
    }
}
