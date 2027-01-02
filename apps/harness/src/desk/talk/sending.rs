use std::path::PathBuf;
use std::time::SystemTime;

use super::{Talk, Told};
use crate::server::command::Command;
use crate::server::small::SmallPurpose;
use crate::thread::context::from_agent::framed;
use crate::thread::message::{ImageFile, Message, Outgoing};
use crate::thread::opening::held::Sent;
use crate::thread::state::Retry;
use crate::thread::topics::SmallRequest;

impl Talk {
    pub fn typed(&mut self, composed: u32, text: String) {
        let has_text = !text.trim().is_empty();
        self.draft.typed(composed, text);
        self.forget_emptied();
        self.tell(Told::UnsentChanged);
        if has_text {
            self.wake();
        }
    }

    pub fn submit(&mut self, message: Message) -> bool {
        if !self.takes_message() {
            return false;
        }
        let text = message.text.clone();
        let Some(sent) = self.thread.send(message) else {
            return false;
        };
        self.copy.save_queue_too();
        self.go(sent);
        self.tell(Told::Prompted(text));
        self.tell(Told::Stirred);
        true
    }

    pub(super) fn go(&mut self, sent: Sent) {
        match sent {
            Sent::Now(outgoing) => self.prompt(outgoing),
            Sent::Ask(request) => self.ask_small(request),
            Sent::Held => {
                self.save();
                self.wake();
            }
        }
    }

    fn prompt(&mut self, outgoing: Outgoing) {
        self.copy.save_queue_too();
        self.save();
        let Outgoing {
            id,
            uuid,
            message,
            context,
        } = outgoing;
        let runs = self.thread.runs_notice();
        let fork = self.thread.fork_notice(&message.text);
        let fork = fork.as_deref().into_iter();
        let told = fork
            .chain(self.thread.symbols_notice())
            .chain(runs.as_deref());
        let notes = self.thread.notes_to_send(id);
        let earlier = context.as_ref().map(|context| context.text.as_str());
        let brief = self.thread.brief_to_send(id);
        let in_front = told.chain(notes).chain(brief).chain(earlier);
        let in_front: Vec<&str> = in_front.collect();
        self.command(Command::Prompt {
            thread: self.thread.id,
            message: id,
            uuid,
            text: framed(&message, self.thread.names()),
            images: self.paths(&message.images),
            context: (!in_front.is_empty()).then(|| in_front.join("\n\n")),
        });
    }

    pub fn compact_at_rest(&mut self) {
        let Some(outgoing) = self.thread.compact_at_rest(SystemTime::now()) else {
            return;
        };
        self.save();
        self.command(Command::Prompt {
            thread: self.thread.id,
            message: outgoing.id,
            uuid: outgoing.uuid,
            text: outgoing.message.text,
            images: Vec::new(),
            context: None,
        });
    }

    pub(super) fn steer_with(&mut self, outgoing: Outgoing) {
        self.copy.save_queue_too();
        self.save();
        let Outgoing {
            id, uuid, message, ..
        } = outgoing;
        let notes = self.thread.notes_to_send(id).into_iter();
        let in_front: Vec<&str> = notes.chain(self.thread.brief_to_send(id)).collect();
        self.command(Command::Steer {
            thread: self.thread.id,
            message: id,
            uuid,
            text: framed(&message, self.thread.names()),
            images: self.paths(&message.images),
            context: (!in_front.is_empty()).then(|| in_front.join("\n\n")),
        });
    }

    fn paths(&self, files: &[ImageFile]) -> Vec<PathBuf> {
        files
            .iter()
            .map(|file| self.pictures.folder().join(&file.0))
            .collect()
    }

    fn ask_small(&mut self, request: SmallRequest) {
        self.save();
        self.command(Command::AskSmall {
            thread: self.thread.id,
            purpose: SmallPurpose::Topics,
            harness: self.thread.harness().to_string(),
            instructions: request.instructions.to_string(),
            text: request.text,
            form: request.form,
            request: request.number,
        });
    }

    pub(super) fn stop_small(&self) {
        self.command(Command::StopSmall {
            thread: self.thread.id,
            purpose: SmallPurpose::Topics,
        });
    }

    pub(in crate::desk) fn give_back(&mut self, message: Message) {
        if self.drop_go(&message) {
            return;
        }
        if message.stays_out_of_box() {
            self.thread.queue_mut().put_first(message);
        } else {
            let message = self.taken_apart(message);
            self.note_back(&message.text);
            self.draft.put_first(message.text);
            self.in_box.give_back(message.images);
        }
        self.unsent_changed();
    }

    pub(super) fn give_up_held(&mut self) -> bool {
        self.forget_by_hand();
        if self.thread.preparing().is_some() {
            self.stop_small();
        }
        let held = self.thread.give_up_held();
        let is_held = held.is_some();
        if let Some(message) = held {
            self.give_back(message);
        }
        self.take_back_go();
        is_held
    }

    pub fn stop_by_user(&mut self) {
        self.set_halted(true);
        let was_back = self.written().is_back;
        self.stop();
        if !was_back {
            self.forget_returned();
        }
    }

    pub(super) fn set_halted(&mut self, halted: bool) {
        if self.halted != halted {
            self.halted = halted;
            self.tell(Told::Halted(halted));
        }
    }

    pub fn stop(&mut self) {
        if !self.give_up_held() && self.thread.stop() {
            self.command(Command::Interrupt {
                thread: self.thread.id,
            });
        }
    }

    pub fn hold(&mut self) {
        let queue = self.thread.queue_mut();
        queue.hold();
        queue.settle();
    }

    pub fn retry(&mut self) {
        if self.copy.problem().is_some() {
            self.release_agents();
            self.read_copy();
            return;
        }
        let retry = self.thread.retry();
        if retry.is_some() {
            self.release_agents();
            self.send_waiting();
        }
        match retry {
            Some(Retry::Open) if self.connection.is_some() => self.open_anew(),
            Some(Retry::Open | Retry::Connect) => {
                self.asked = false;
                self.tell(Told::Connect);
            }
            Some(Retry::GoOn) | None => {}
        }
    }
}
