use super::{Talk, Told};
use crate::server::command::Command;
use crate::server::work::Task;
use crate::store::record::GroupRecord;
use crate::thread::state::State;
use crate::thread::tool_call::run::RunState;

impl Talk {
    pub fn leave(&mut self) {
        self.save();
        self.close();
        self.save();
    }

    pub fn close(&mut self) {
        self.give_up_held();
        if self.thread.close() {
            self.command(Command::Close {
                thread: self.thread.id,
            });
            if self.connection.is_some() {
                self.thread.wait_for_end();
            }
            self.save();
        }
    }

    pub fn has_to_deliver(&self) -> bool {
        let queue = self.thread.queue();
        let has_waiting = queue.has_ready() && !queue.is_held();
        let is_reading = self.copy.is_reading();
        let is_parked = !self.parked.is_empty();
        self.thread.is_busy()
            || is_reading
            || is_parked
            || has_waiting && self.unreadable().is_none()
    }

    pub fn has_to_send(&self) -> bool {
        let queue = self.thread.queue();
        !self.parked.is_empty() || queue.has_ready() && !queue.is_held()
    }

    pub fn sends_itself(&self) -> bool {
        let has_failed = matches!(self.thread.state(), State::Failed(_));
        self.has_to_send() && !has_failed && self.unreadable().is_none()
    }

    pub fn holds_message(&self) -> bool {
        let queue = self.thread.queue();
        queue.is_held() || self.copy.is_reading() && queue.messages().next().is_some()
    }

    pub fn heed_notes(&mut self, group: Option<&GroupRecord>) {
        self.thread.heed_notes(group);
    }

    pub fn heed_runs(&mut self, tasks: &[Task]) {
        self.thread.heed_runs(tasks);
        self.save();
    }

    pub fn end_runs(&mut self, state: RunState) {
        self.thread.end_runs(state);
        self.save();
    }

    pub fn heed_symbols(&mut self, has_symbols: bool) {
        self.has_symbols = has_symbols;
    }

    pub fn keep_in_box(&mut self, composed: u32, text: String) {
        self.draft.sent(composed);
        self.draft.put_last(text);
        self.tell(Told::UnsentChanged);
    }
}
