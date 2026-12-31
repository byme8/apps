use super::message::{Message, MessageId};
use super::state::{Problem, State};
use super::steering::InFlight;
use super::{Outcome, Thread};
use crate::server::event::{Event, Failure, FailureKind, SessionFailure, StopReason, Update};

impl Outcome {
    fn given_back_taken(message: Message) -> Self {
        if message.from.is_some() {
            Self::GiveBackTaken(message)
        } else {
            Self::GiveBack(message)
        }
    }
}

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
            Event::Taken { thread, message } if thread == self.id => {
                self.taken(message);
                return self.notices_taken(message).into_iter().collect();
            }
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
            Event::SmallAnswered {
                thread,
                request,
                outcome,
            } if thread == self.id => self.small_answered(request, outcome),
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
                let ended = self.end_turn(reason, &unread, continues);
                return ended.into_iter().collect();
            }
            Update::Failed { failure, unread } => return self.fail(failure, unread),
            Update::Title { .. } if self.keeps_title() => {}
            Update::Title { title } => return vec![Outcome::Titled(title)],
            Update::LookUp { lookup, what } => return vec![Outcome::LookUp { lookup, what }],
            Update::HarnessCall { call, what } => return vec![Outcome::HarnessCall { call, what }],
            Update::Background { working } => {
                let has_worked = std::mem::replace(&mut self.works_behind, working);
                if has_worked && !working && self.state == State::Idle {
                    return vec![Outcome::TurnEnded];
                }
            }
            Update::SubAgents { list } => self.sub_agents.follow(list, &self.harness),
            Update::SubAgentStep { id, step } => self.sub_agents.did(&id, step),
            Update::Usage(usage) => self.usage = Some(usage),
            Update::Commands(commands) => self.offer.commands = commands,
            Update::Session { session } => return self.move_to(session).into_iter().collect(),
            Update::Mark { mark } => self.marked(mark),
            Update::Text(_)
            | Update::Thought(_)
            | Update::Tool(_)
            | Update::Plan(_)
            | Update::Read { .. }
            | Update::Compacted { .. }
            | Update::Limits { .. }
            | Update::Tasks { .. }
            | Update::Process { .. }
            | Update::RunShells { .. }
            | Update::Summary { .. } => {}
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
            let by = self.stopped_by.take().filter(|_| self.stopping);
            let holds = if by.is_some() {
                self.steering.steered.iter().any(|sent| !sent.is_taken)
            } else {
                self.stopping || reason != StopReason::EndTurn
            };
            if reason == StopReason::Refusal {
                self.steered_notes_unread();
            }
            self.settle_steered(unread, holds);
            self.stopping = false;
            let has_cleared = reason == StopReason::EndTurn && self.is_clearing();
            let sent = self.sent.take();
            if let Some(sent) = &sent {
                self.transcript.deliver(sent.outgoing.id);
                if reason == StopReason::Refusal {
                    self.notices_refused(sent);
                    self.notes_unread(sent.notes.as_ref());
                }
            }
            let has_context = sent.is_some_and(|sent| sent.carried.is_some());
            self.owes_context |= has_context && reason == StopReason::Refusal;
            match by.filter(|_| reason == StopReason::Cancelled) {
                Some(by) => self
                    .transcript
                    .note(format!("Stopped by the agent of “{by}”")),
                None => self.transcript.end_turn(reason),
            }
            if has_cleared {
                self.clear_unseen();
            }
            self.settle_mark();
            Outcome::TurnEnded
        })
    }

    fn keeps_title(&self) -> bool {
        let sent = self.sent.as_ref();
        let is_carrying = sent.is_some_and(|sent| sent.carried.is_some());
        is_carrying || self.owes_context || self.transcript.has_context()
    }

    fn is_copy_lost(&self, failure: &SessionFailure) -> bool {
        failure.kind == FailureKind::Gone && self.is_resuming && self.state == State::Loading
    }

    fn fail(&mut self, failure: SessionFailure, unread: Option<Vec<MessageId>>) -> Vec<Outcome> {
        if self.is_copy_lost(&failure) {
            self.forget_session();
            self.not_opened();
            return vec![Outcome::OpenAnew];
        }
        let sent = self.sent.take();
        let needs_sign_in = failure.kind == FailureKind::SignIn;
        let is_refused = |sent: &InFlight| needs_sign_in || !sent.is_taken;
        let with_context = sent.as_ref().filter(|sent| sent.carried.is_some());
        let has_failed_with_context = with_context.is_some_and(|sent| {
            !is_refused(sent) && !self.transcript.is_answered(sent.outgoing.id)
        });
        self.owes_context |= with_context.is_some_and(is_refused);
        if has_failed_with_context {
            self.forget_session();
        }
        match unread.filter(|_| !self.session_ended && !failure.session_ended) {
            Some(unread) => self.settle_steered(&unread, true),
            None => self.take_back_steered(),
        }
        self.stopping = false;
        self.session_ended |= failure.session_ended;
        if self.session_ended {
            self.stop_sub_agents();
        }
        self.close_requests();
        self.not_opened();
        let problem = match failure.kind {
            FailureKind::SignIn => Problem::SignIn(failure.message),
            FailureKind::Folder => Problem::Folder(failure.message),
            FailureKind::Agent | FailureKind::Gone => Problem::Agent(Failure {
                message: failure.message,
                stderr: failure.detail,
            }),
        };
        self.state.fail(problem, self.session_ended);
        let is_withdrawn = |sent: &InFlight| is_refused(sent) || has_failed_with_context;
        let sent = sent.filter(|sent| is_withdrawn(sent) || failure.session_ended);
        let given_back = sent.map(|sent| {
            if is_withdrawn(&sent) {
                self.transcript.withdraw(sent.outgoing.id);
                self.notices_refused(&sent);
                self.withdraw_notes(sent.notes.as_ref());
                if let Some(note) = sent.carried.and_then(|carried| carried.note) {
                    self.transcript.withdraw_note(note);
                    self.topics.take_back(note);
                }
                Outcome::GiveBack(sent.outgoing.message)
            } else {
                Outcome::given_back_taken(sent.outgoing.message)
            }
        });
        self.settle_mark();
        given_back.into_iter().collect()
    }

    pub(super) fn disconnect(&mut self, reason: Failure) -> Vec<Outcome> {
        let sent = self.sent.take();
        self.take_back_steered();
        self.stopping = false;
        self.session_ended = true;
        self.stop_sub_agents();
        self.close_requests();
        self.not_opened();
        self.state.fail(Problem::Disconnected(reason), true);
        let Some(sent) = sent else {
            return Vec::new();
        };
        if sent.is_taken {
            return vec![Outcome::given_back_taken(sent.outgoing.message)];
        }
        self.transcript.withdraw(sent.outgoing.id);
        vec![Outcome::GiveBack(sent.outgoing.message)]
    }
}
