use crate::thread::message::MessageId;
use crate::thread::steering::InFlight;
use crate::thread::{Outcome, Thread};

const ON: &str = "<symbol_tools>\nThe user has switched symbol tools on for this folder. From now on you have tools of Harness that find, read and change code by symbol, and run_worker for commands; use them as their descriptions say. The shell is gone, and the file tools refuse indexed source files. What was said about them earlier in this conversation does not count any more.\n</symbol_tools>";
const OFF: &str = "<symbol_tools>\nThe user has switched symbol tools off for this folder. The tools of Harness that find, read and change code by symbol are gone, and so is run_worker: do not call them. The shell is back, and the file tools open source files again. What was said about them earlier in this conversation does not count any more.\n</symbol_tools>";

#[derive(Default)]
pub struct Symbols {
    is_on: bool,
    told_by: Option<MessageId>,
}

impl Thread {
    pub fn begins_with(&mut self, symbols: bool) {
        self.symbols.is_on = symbols;
    }

    pub fn has_symbols(&self) -> Option<bool> {
        self.connected().then_some(self.symbols.is_on)
    }

    pub fn symbols_notice(&self) -> Option<&'static str> {
        let text = if self.symbols.is_on { ON } else { OFF };
        self.owes_symbols_notice().then_some(text)
    }

    fn owes_symbols_notice(&self) -> bool {
        let session = self.session.as_ref();
        session.is_some_and(|session| session.has_symbols != self.symbols.is_on)
    }

    pub(in crate::thread) fn knows_symbols(&mut self) {
        self.symbols.told_by = None;
        if let Some(session) = &mut self.session {
            session.has_symbols = self.symbols.is_on;
        }
    }

    pub(in crate::thread) fn forget_symbols_notice(&mut self, has_lost_last: bool) {
        let was_told = self.symbols.told_by.take().is_some();
        let is_doubtful = has_lost_last && (was_told || self.symbols.is_on);
        if let Some(session) = self.session.as_mut().filter(|_| is_doubtful) {
            session.has_symbols = !self.symbols.is_on;
        }
    }

    pub(in crate::thread) fn notices_taken(&mut self, id: MessageId) -> Option<Outcome> {
        let is_prompt = self
            .sent
            .as_ref()
            .is_some_and(|sent| sent.outgoing.id == id);
        if is_prompt && self.owes_symbols_notice() {
            self.knows_symbols();
            self.symbols.told_by = Some(id);
        }
        if is_prompt {
            self.runs_notice_taken(id);
        }
        self.fork_taken(id)
    }

    pub(in crate::thread) fn notices_refused(&mut self, sent: &InFlight) {
        let told_by = &mut self.symbols.told_by;
        let has_told = told_by.take_if(|id| *id == sent.outgoing.id).is_some();
        if let Some(session) = self.session.as_mut().filter(|_| has_told) {
            session.has_symbols = !self.symbols.is_on;
        }
        self.runs_notice_refused(sent);
        self.fork_refused(sent);
    }
}
