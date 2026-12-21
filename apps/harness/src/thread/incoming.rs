use super::Thread;
use super::options::Options;
use super::state::Problem;
use super::transcript::Speaker;
use crate::server::event::{Event, Failure, FailureKind, SessionFailure, StopReason, Update};

impl Thread {
    pub fn apply(&mut self, event: Event) -> Option<String> {
        match event {
            Event::Created {
                thread,
                session,
                options,
            } if thread == self.id => {
                self.session = Some(session);
                self.session_ended = false;
                self.options = Options::new(options);
                self.state.created();
            }
            Event::Update { thread, update } if thread == self.id => return self.update(update),
            Event::OptionAnswered {
                thread,
                option,
                outcome,
            } if thread == self.id => self.options.answer(&option, outcome),
            Event::RequestAnswered {
                thread,
                request,
                refused,
            } if thread == self.id => self.request_answered(request, refused),
            Event::Closed { reason } => self.disconnect(reason),
            _ => {}
        }
        None
    }

    fn update(&mut self, update: Update) -> Option<String> {
        match update {
            Update::Text(chunk) => self.transcript.join(Speaker::Agent, chunk),
            Update::UserText(chunk) => self.transcript.join(Speaker::User, chunk),
            Update::Thought(chunk) => self.transcript.join(Speaker::Thought, chunk),
            Update::Tool(patch) => {
                self.transcript.tool(patch);
                if self.stopping {
                    self.transcript.cancel_turn();
                }
            }
            Update::Permission(asked) => self.ask_permission(asked),
            Update::Question(asked) => self.ask_question(asked),
            Update::PermissionClosed { request } | Update::QuestionClosed { request } => {
                self.request_closed(request);
            }
            Update::Plan(steps) => self.transcript.plan(steps),
            Update::Options(offered) => self.options.replace(offered),
            Update::TurnEnded { reason } => self.end_turn(reason),
            Update::Failed(failure) => return self.fail(failure),
        }
        None
    }

    fn end_turn(&mut self, reason: StopReason) {
        if self.state.turn_ended() {
            if reason == StopReason::Cancelled {
                self.close_requests();
            }
            self.stopping = false;
            self.sent = None;
            self.transcript.end_turn(reason);
        }
    }

    fn fail(&mut self, failure: SessionFailure) -> Option<String> {
        let sent = self.sent.take();
        self.stopping = false;
        self.session_ended |= failure.session_ended;
        self.close_requests();
        let problem = match failure.kind {
            FailureKind::SignIn => Problem::SignIn(failure.message),
            FailureKind::Folder => Problem::Folder(failure.message),
            FailureKind::Agent => Problem::Agent(Failure {
                message: failure.message,
                stderr: failure.detail,
            }),
        };
        let refused = failure.kind == FailureKind::SignIn;
        self.state.fail(problem, failure.session_ended);
        let refused = sent.filter(|_| refused)?;
        self.transcript.withdraw(&refused);
        Some(refused)
    }

    fn disconnect(&mut self, reason: Failure) {
        self.sent = None;
        self.stopping = false;
        self.session_ended = true;
        self.close_requests();
        self.state.fail(Problem::Disconnected(reason), true);
    }
}
