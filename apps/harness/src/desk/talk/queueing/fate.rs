use crate::desk::talk::{Talk, Told};
use crate::server::command::Command;
use crate::thread::context::told::told;
use crate::thread::message::Message;
use crate::thread::state::State;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Fate {
    Starts,
    Steered { is_asked: bool },
    Later,
    Waits,
    Held,
    Halted,
    Failed,
    Unreadable,
    Unknown,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Stopped {
    Told { has_waiting: bool },
    Halted,
    Nothing,
    Failed,
}

impl Talk {
    pub fn fate(&self) -> Fate {
        let thread = &self.thread;
        let queue = thread.queue();
        let has_unsettled = thread.unsettled().next().is_some();
        let has_other_work = thread.in_turn() || thread.is_held() || has_unsettled;
        if self.waits {
            Fate::Waits
        } else if self.halted {
            Fate::Halted
        } else if self.unreadable().is_some() {
            Fate::Unreadable
        } else if matches!(thread.state(), State::Failed(_)) {
            Fate::Failed
        } else if thread.mode_due().is_some()
            || queue.is_held()
            || thread.is_stopping() && has_unsettled
        {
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

    pub fn take_in(&mut self, message: Message, fate: Fate) {
        let queue = self.thread.queue_mut();
        match fate {
            Fate::Starts | Fate::Steered { .. } | Fate::Later => queue.push(message),
            Fate::Waits
            | Fate::Held
            | Fate::Halted
            | Fate::Failed
            | Fate::Unreadable
            | Fate::Unknown => queue.push_held(message),
        }
    }

    pub fn go_on_with_queue(&mut self, fate: Fate) {
        match fate {
            Fate::Starts => self.send_waiting(),
            Fate::Steered { .. } => {
                if let Some(last) = self.thread.queue().messages().count().checked_sub(1) {
                    self.steer_now(last);
                }
            }
            _ => {}
        }
        self.tell(Told::UnsentChanged);
    }

    pub fn stop_by_agent(&mut self, by: &str) -> Stopped {
        let queue = self.thread.queue();
        let has_waiting = queue.has_ready() && !queue.is_held();
        if !self.thread.is_busy() && (!has_waiting || self.unreadable().is_some()) {
            return match self.thread.state() {
                State::Failed(_) => Stopped::Failed,
                _ => Stopped::Nothing,
            };
        }
        self.hold();
        if !self.give_up_held() && self.thread.stop_by_agent(by) {
            self.command(Command::Interrupt {
                thread: self.thread.id,
            });
        }
        self.tell(Told::UnsentChanged);
        if self.halted {
            return Stopped::Halted;
        }
        let is_queued = self.thread.queue().messages().next().is_some();
        let is_steered = self.thread.unsettled().next().is_some();
        Stopped::Told {
            has_waiting: is_queued || is_steered,
        }
    }

    pub fn told(&self, position: Option<u64>, count: usize, from: usize) -> Option<String> {
        let thread = &self.thread;
        let tell = || told(thread.transcript(), position, count, from, thread.names());
        self.copy.is_shown().then(tell)
    }
}
