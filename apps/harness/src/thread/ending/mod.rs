mod line;
#[cfg(test)]
mod tests;
mod turn_end;

pub use line::{LastSaid, cut, cut_at, last_said, line_of};

use super::Thread;
use super::state::State;
use crate::server::event::{OwnTurn, StopReason, Update};
use crate::thread::transcript::notes::words_of;

pub const BY_USER: &str = "Stopped by you";
const STOPPED: &str = "Stopped";

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum End {
    Replied(String),
    Silent,
    Cleared,
    Stopped(String),
    Failed(Option<String>),
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub enum Course {
    #[default]
    Rests,
    Goes,
    Ended(End),
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Turned {
    count: u64,
    pub course: Course,
}

#[derive(Default)]
pub struct Ending {
    turned: Turned,
    since: u64,
    pending: Option<End>,
    has_command: bool,
}

pub fn stopped_by(by: &str) -> String {
    format!("Stopped by the agent of “{by}”")
}

pub(super) fn is_command(text: &str) -> bool {
    let name = text.trim_start().strip_prefix('/');
    let name = name.and_then(|rest| rest.split_whitespace().next());
    name.is_some_and(|name| !name.contains('/'))
}

pub(super) fn can_answer(update: &Update) -> bool {
    match update {
        Update::Text(chunk) => !chunk.is_output,
        Update::Thought(_) | Update::Tool(_) => true,
        _ => false,
    }
}

impl Ending {
    fn begin(&mut self) {
        self.turned.count += 1;
        self.turned.course = Course::Goes;
        self.pending = None;
        self.has_command = false;
    }

    fn goes(&self) -> bool {
        self.turned.course == Course::Goes
    }

    fn is_owed(&self) -> bool {
        self.goes() && self.pending.is_none()
    }

    fn end(&mut self, end: End) {
        self.pending = None;
        self.has_command = false;
        self.turned.course = Course::Ended(end);
    }
}

impl Thread {
    pub fn turned(&self) -> &Turned {
        &self.ending.turned
    }

    pub(super) fn message_left(&mut self) {
        self.ending.since = self.transcript.last();
        let sent = self.sent.as_ref();
        let is_command = sent.is_some_and(|sent| is_command(&sent.outgoing.message.text));
        if is_command {
            self.ending.has_command = true;
        } else {
            self.ending.begin();
        }
    }

    pub(super) fn command_answered(&mut self) {
        if self.ending.has_command && !self.is_compacting_at_rest() {
            self.ending.begin();
        }
    }

    fn replied(&self) -> End {
        let reply = line::reply_since(self.transcript.entries(), self.ending.since);
        reply.map_or(End::Silent, End::Replied)
    }

    fn end_for(&self, reason: StopReason, stopped: Option<String>) -> End {
        match (reason, words_of(reason)) {
            (StopReason::Cancelled, _) => End::Stopped(stopped.unwrap_or(STOPPED.to_string())),
            (_, Some(words)) => End::Stopped(line_of(words)),
            (_, None) => self.replied(),
        }
    }

    fn turn_over(&mut self, reason: StopReason, stopped: Option<String>) {
        if self.is_compacting_at_rest() {
            self.ending.has_command = false;
            return;
        }
        let was_command = std::mem::take(&mut self.ending.has_command);
        if was_command && reason != StopReason::EndTurn {
            self.ending.begin();
        }
        if self.ending.is_owed() {
            self.ending.pending = Some(self.end_for(reason, stopped));
        }
        self.settle_end();
    }

    pub(super) fn settle_end(&mut self) {
        if !self.works_behind()
            && self.ending.goes()
            && let Some(end) = self.ending.pending.take()
        {
            self.ending.turned.course = Course::Ended(end);
        }
    }

    pub(super) fn own_turn(&mut self, told: OwnTurn) {
        if self.in_turn() {
            return;
        }
        let end = match told {
            OwnTurn::Began => {
                self.ending.since = self.transcript.last();
                self.ending.begin();
                return;
            }
            OwnTurn::Ended { reason } => {
                self.brief_settled();
                self.end_for(reason, None)
            }
            OwnTurn::Failed { message } => End::Failed(Some(line_of(&message))),
        };
        if self.ending.is_owed() {
            self.ending.pending = Some(end);
            self.settle_end();
        }
    }

    fn cleared(&mut self) {
        self.forget_instructions();
        self.ending.begin();
        self.ending.pending = Some(End::Cleared);
        self.settle_end();
    }

    fn cut_off(&mut self, by: Option<&str>) {
        let words = by.map_or_else(|| BY_USER.to_string(), |by| cut(&stopped_by(by)));
        if self.ending.goes() {
            self.ending.end(End::Stopped(words));
        }
    }

    pub(super) fn end_with_agent(&mut self) {
        self.ending.has_command = false;
        if self.ending.goes() {
            let pending = self.ending.pending.take();
            let end = pending.unwrap_or(End::Stopped(STOPPED.to_string()));
            self.ending.end(end);
        }
    }

    pub(super) fn has_to_lose(&self) -> bool {
        let is_waiting = self.queue.has_ready() && !self.queue.is_held();
        let is_at_work = self.in_turn() || self.is_held() || self.ending.is_owed();
        !self.is_compacting_at_rest() && (is_at_work || is_waiting)
    }

    pub(super) fn has_failed(&mut self, had_to_lose: bool) {
        if had_to_lose && matches!(self.state, State::Failed(_)) {
            self.fail_turn();
        } else {
            self.settle_end();
        }
    }

    pub fn fail_turn(&mut self) {
        if !self.ending.goes() {
            self.ending.turned.count += 1;
        }
        self.ending.end(End::Failed(None));
    }

    pub fn stop_by_agent(&mut self, by: &str) -> bool {
        if self.stopping {
            return false;
        }
        let has_stopped = self.stop_for(Some(by));
        self.stopped_by = self.stopping.then(|| by.to_string());
        has_stopped
    }

    pub fn stop(&mut self) -> bool {
        self.stop_for(None)
    }

    fn stop_for(&mut self, by: Option<&str>) -> bool {
        self.stopped_by = None;
        let is_in_turn = self.in_turn();
        let has_work = is_in_turn || self.works_behind() || self.has_requests();
        self.works_behind = false;
        if has_work {
            self.stopping = is_in_turn;
            self.close_requests();
            self.state.resume();
        }
        if !is_in_turn {
            self.cut_off(by);
        }
        has_work
    }
}
