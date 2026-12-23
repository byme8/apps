use crate::server::event::{Event, Update};
use crate::thread::session::SessionState;
use crate::thread::state::State;
use crate::thread::{Outcome, Thread};

impl Thread {
    pub fn is_closing(&self) -> bool {
        self.is_closing
    }

    pub fn wait_for_end(&mut self) {
        self.is_closing = true;
    }

    fn ended(&mut self) {
        self.is_closing = false;
        let is_used = self.session.as_ref().is_some_and(SessionState::is_used);
        self.is_resuming = is_used && self.state == State::Loading;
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
                update: Update::Permission(_) | Update::Question(_) | Update::Failed { .. },
                ..
            } => {}
            Event::Update { thread, update } if thread == self.id => {
                let outcomes = self.update(update);
                self.sleep();
                return outcomes;
            }
            _ => {}
        }
        Vec::new()
    }
}
