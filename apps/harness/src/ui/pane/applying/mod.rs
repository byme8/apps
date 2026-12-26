use std::sync::Arc;

use gpui::Context;

use super::{Pane, PaneEvent};
use crate::server::command::Command;
use crate::server::event::{Event, Usage};
use crate::store::record::NotesSeen;
use crate::thread::state::{Problem, State};
use crate::thread::sub_agents::SubAgent;
use crate::thread::{Outcome, Thread};

#[derive(PartialEq, Eq)]
pub struct Announced {
    state: State,
    is_busy: bool,
    has_permission: bool,
    has_question: bool,
    usage: Option<Usage>,
    sub_agents: Arc<[SubAgent]>,
    notes_seen: Option<NotesSeen>,
}

impl Announced {
    pub fn starting_with(notes_seen: Option<NotesSeen>) -> Self {
        Self {
            notes_seen,
            state: State::Closed,
            is_busy: false,
            has_permission: false,
            has_question: false,
            usage: None,
            sub_agents: Arc::default(),
        }
    }

    fn has_newly_failed(&self, before: &Self) -> bool {
        let State::Failed(problem) = &self.state else {
            return false;
        };
        let has_lost_agent =
            before.state == State::Idle && !matches!(problem, Problem::Disconnected(_));
        let is_new = !matches!(before.state, State::Failed(_));
        is_new && (before.is_busy || has_lost_agent)
    }
}

impl From<&Thread> for Announced {
    fn from(thread: &Thread) -> Self {
        Self {
            state: thread.state().clone(),
            is_busy: thread.is_busy(),
            has_permission: !thread.permissions().is_empty(),
            has_question: !thread.questions().is_empty(),
            usage: thread.usage(),
            sub_agents: thread.sub_agents().clone(),
            notes_seen: thread.notes_seen(),
        }
    }
}

impl Pane {
    pub fn apply(&mut self, event: Event, cx: &mut Context<Self>) {
        if !self.awaited.takes(&event) {
            return;
        }
        let steered = self.thread.unsettled().count();
        let was_preparing = self.thread.preparing().is_some();
        let was_closing = self.thread.is_closing();
        let requests = self.thread.open_requests();
        let outcomes = self.thread.apply(event);
        if self.thread.open_requests() > requests {
            cx.emit(PaneEvent::Stirred);
        }
        let has_closed = was_closing && !self.thread.is_closing();
        if has_closed {
            self.begin(cx);
        }
        if steered != self.thread.unsettled().count() {
            cx.emit(PaneEvent::UnsentChanged);
        }
        for outcome in outcomes {
            self.follow(outcome, cx);
        }
        if has_closed {
            self.save(cx);
        }
        if was_preparing && !self.thread.is_held() {
            self.stop_small();
        }
        if let Some(sent) = self.thread.release() {
            self.go(sent, cx);
        }
        self.keep_offer(cx);
        self.send_waiting(cx);
        self.go_on_by_hand(cx);
        cx.notify();
    }

    fn follow(&mut self, outcome: Outcome, cx: &mut Context<Self>) {
        match outcome {
            Outcome::GiveBack(message) => self.give_back(message, cx),
            Outcome::GiveBackTaken(message) => {
                self.thread.queue_mut().put_first_taken(message);
                self.unsent_changed(cx);
            }
            Outcome::TurnEnded => cx.emit(PaneEvent::TurnEnded),
            Outcome::Titled(title) => cx.emit(PaneEvent::Titled(title)),
            Outcome::SessionChanged(session) => cx.emit(PaneEvent::SessionChanged(session)),
            Outcome::OptionPicked { option: id, value } => {
                cx.emit(PaneEvent::OptionPicked { id, value });
            }
            Outcome::OptionsChanged => cx.emit(PaneEvent::OptionsChanged),
            Outcome::OpenAnew => self.open_anew(cx),
            Outcome::LookUp { lookup, what } => self.look_up(lookup, what, cx),
            Outcome::HarnessCall { call, what } => cx.emit(PaneEvent::HarnessCall { call, what }),
            Outcome::Restore { option, value } => self.command(Command::SetOption {
                thread: self.thread.id,
                option,
                value,
            }),
        }
    }

    pub(super) fn announce(&mut self, cx: &mut Context<Self>) {
        let now = Announced::from(&self.thread);
        if self.announced.notes_seen != now.notes_seen {
            cx.emit(PaneEvent::NotesSeen(now.notes_seen));
        }
        if now.has_newly_failed(&self.announced) {
            cx.emit(PaneEvent::Stirred);
        }
        if self.announced != now {
            self.announced = now;
            self.save(cx);
            cx.emit(PaneEvent::Changed);
        }
        self.save_soon(cx);
        self.queue_changed(cx);
    }

    pub fn wrote_notes(&mut self, seen: Option<NotesSeen>, cx: &mut Context<Self>) {
        self.thread.wrote_notes(seen);
        self.announce(cx);
    }

    pub fn has_to_deliver(&self) -> bool {
        let queue = self.thread.queue();
        let has_waiting = queue.has_ready() && !queue.is_held();
        self.thread.is_busy() || has_waiting && !self.copy.is_unreadable()
    }

    pub fn hold(&mut self) {
        let queue = self.thread.queue_mut();
        queue.hold();
        queue.settle();
    }
}
