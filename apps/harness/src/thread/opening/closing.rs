use std::sync::Arc;

use crate::server::event::{Event, Update};
use crate::thread::session::SessionState;
use crate::thread::state::State;
use crate::thread::{Outcome, Thread};

impl Thread {
    pub fn is_closing(&self) -> bool {
        self.is_closing
    }

    pub fn heard_agent(&self) -> &str {
        self.leaving.as_ref().unwrap_or(&self.harness)
    }

    pub fn wait_for_end(&mut self) {
        self.is_closing = true;
    }

    fn hear_left(&mut self, left: &Arc<str>, update: Update) {
        match update {
            Update::Text(_) | Update::Thought(_) | Update::Tool(_) | Update::Plan(_) => {
                self.transcript.take_late(self.held(), left, update);
            }
            Update::Mark { mark } => {
                if let Some(session) = self.others.get_mut(&**left) {
                    session.mark = Some(mark);
                }
            }
            _ => {}
        }
    }

    fn ended(&mut self) {
        self.is_closing = false;
        self.leaving = None;
        let is_used = self.session.as_ref().is_some_and(SessionState::is_used);
        self.is_resuming = is_used && self.state == State::Loading;
    }

    pub fn note_ended(&mut self, tasks: &[String]) {
        let names: Vec<String> = tasks.iter().map(|name| format!("“{name}”")).collect();
        if !names.is_empty() {
            let names = names.join(", ");
            self.transcript.note(format!(
                "Ended in the background, because this conversation was idle: {names}"
            ));
        }
    }

    pub(in crate::thread) fn hear_late(&mut self, event: Event) -> Vec<Outcome> {
        match event {
            Event::Ended { thread } if thread == self.id => self.ended(),
            Event::Closed { reason } => {
                self.ended();
                if self.state != State::Closed {
                    return self.disconnect(reason);
                }
            }
            Event::Update {
                update:
                    Update::Permission(_)
                    | Update::Question(_)
                    | Update::LookUp { .. }
                    | Update::HarnessCall { .. }
                    | Update::Background { .. }
                    | Update::OwnTurn(_)
                    | Update::SubAgents { .. }
                    | Update::SubAgentStep { .. }
                    | Update::Failed { .. },
                ..
            } => {}
            Event::Update { thread, update } if thread == self.id => {
                if let Some(left) = self.leaving.clone() {
                    self.hear_left(&left, update);
                    return Vec::new();
                }
                let outcomes = self.update(update);
                self.sleep();
                return outcomes;
            }
            _ => {}
        }
        Vec::new()
    }
}
