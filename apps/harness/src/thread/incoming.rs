use super::message::MessageId;
use super::state::{Problem, State};
use super::steering::InFlight;
use super::{Outcome, Thread};
use crate::server::event::{Event, Failure, FailureKind, SessionFailure, StopReason, Update};

impl Thread {
    pub fn apply(&mut self, event: Event) -> Vec<Outcome> {
        if self.is_closing {
            return self.hear_late(event);
        }
        if self.state == State::Closed {
            return Vec::new();
        }
        match event {
            Event::Opened { thread, opened }
                if thread == self.id && self.state == State::Loading =>
            {
                return self.opened(opened);
            }
            Event::Taken { thread, message } if thread == self.id => self.taken(message),
            Event::SteerRefused {
                thread,
                message,
                problem,
            } if thread == self.id => self.steer_refused(message, problem),
            Event::Update { thread, update } if thread == self.id => return self.update(update),
            Event::OptionAnswered {
                thread,
                option,
                outcome,
            } if thread == self.id => return self.option_answered(&option, outcome),
            Event::RequestAnswered {
                thread,
                request,
                refused,
            } if thread == self.id => self.request_answered(request, refused),
            Event::Closed { reason } => return self.disconnect(reason),
            _ => {}
        }
        Vec::new()
    }

    pub(super) fn update(&mut self, update: Update) -> Vec<Outcome> {
        let is_tool = matches!(update, Update::Tool(_));
        let Some(update) = self.transcript.take(update) else {
            if is_tool && self.stopping {
                self.transcript.cancel_turn();
            }
            return Vec::new();
        };
        match update {
            Update::Permission(asked) => self.ask_permission(asked),
            Update::Question(asked) => self.ask_question(asked),
            Update::PermissionClosed { request } | Update::QuestionClosed { request } => {
                self.request_closed(request);
            }
            Update::Options(offered) => {
                self.offered(offered.clone());
                self.options.replace(offered);
                return self.follow_options().into_iter().collect();
            }
            Update::TurnEnded {
                reason,
                unread,
                continues,
            } => {
                return self
                    .end_turn(reason, &unread, continues)
                    .into_iter()
                    .collect();
            }
            Update::Failed { failure, unread } => return self.fail(failure, unread),
            Update::Title { title } => return vec![Outcome::Titled(title)],
            Update::Commands(commands) => self.offer.commands = commands,
            Update::Session { session } => return self.move_to(session).into_iter().collect(),
            Update::Mark { mark } => self.marked(mark),
            Update::Text(_) | Update::Thought(_) | Update::Tool(_) | Update::Plan(_) => {}
        }
        Vec::new()
    }

    fn end_turn(
        &mut self,
        reason: StopReason,
        unread: &[MessageId],
        continues: bool,
    ) -> Option<Outcome> {
        if continues && self.in_turn() {
            self.go_on_with(unread);
            return None;
        }
        self.state.turn_ended().then(|| {
            if reason == StopReason::Cancelled {
                self.close_requests();
            }
            let holds = self.stopping || reason != StopReason::EndTurn;
            self.settle_steered(unread, holds);
            self.stopping = false;
            self.sent = None;
            self.transcript.end_turn(reason);
            self.settle_mark();
            Outcome::TurnEnded
        })
    }

    fn fail(&mut self, failure: SessionFailure, unread: Option<Vec<MessageId>>) -> Vec<Outcome> {
        let sent = self.sent.take();
        match unread.filter(|_| !failure.session_ended) {
            Some(unread) => self.settle_steered(&unread, true),
            None => self.take_back_steered(),
        }
        self.stopping = false;
        self.session_ended |= failure.session_ended;
        self.close_requests();
        self.not_opened();
        let problem = match failure.kind {
            FailureKind::SignIn => Problem::SignIn(failure.message),
            FailureKind::Folder => Problem::Folder(failure.message),
            FailureKind::Gone => Problem::Gone(failure.message),
            FailureKind::Agent => Problem::Agent(Failure {
                message: failure.message,
                stderr: failure.detail,
            }),
        };
        let needs_sign_in = failure.kind == FailureKind::SignIn;
        let is_refused = |sent: &InFlight| needs_sign_in || !sent.is_taken;
        self.state.fail(problem, failure.session_ended);
        let sent = sent.filter(|sent| is_refused(sent) || failure.session_ended);
        let given_back = sent.map(|sent| {
            if is_refused(&sent) {
                self.transcript.withdraw(sent.outgoing.id);
            }
            Outcome::GiveBack(sent.outgoing.message)
        });
        self.settle_mark();
        given_back.into_iter().collect()
    }

    pub(super) fn disconnect(&mut self, reason: Failure) -> Vec<Outcome> {
        let sent = self.sent.take();
        self.take_back_steered();
        self.stopping = false;
        self.session_ended = true;
        self.close_requests();
        self.not_opened();
        self.state.fail(Problem::Disconnected(reason), true);
        let Some(sent) = sent else {
            return Vec::new();
        };
        if !sent.is_taken {
            self.transcript.withdraw(sent.outgoing.id);
        }
        vec![Outcome::GiveBack(sent.outgoing.message)]
    }
}
