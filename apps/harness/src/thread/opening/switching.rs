use super::Picked;
use super::offer::Offer;
use crate::thread::Thread;

impl Thread {
    pub fn belong_to(&mut self, harness: &str) {
        self.harness = harness.into();
        self.transcript.speak_for(&self.harness);
        if self.session.is_none() {
            self.session = self.others.remove(harness);
        }
    }

    pub fn can_switch(&self) -> bool {
        !self.is_busy() && !self.has_requests()
    }

    pub fn turn_to(&mut self, harness: &str, picked: Picked, offer: Offer) {
        let left = std::mem::replace(&mut self.harness, harness.into());
        self.back_to_origin();
        self.forget_fork();
        if let Some(session) = self.session.take() {
            self.others.insert(left.to_string(), session);
        }
        self.session = self.others.remove(harness);
        let closing = self.leaving.take().unwrap_or(left);
        let is_left = self.is_closing && *closing != *harness;
        self.leaving = is_left.then_some(closing);
        self.transcript.speak_for(&self.harness);
        self.is_marked = false;
        self.owes_context = false;
        self.forget_notes();
        self.doubt_brief();
        self.session_ended = true;
        self.usage = None;
        self.stop_sub_agents();
        self.not_opened();
        self.queue.hold();
        self.queue.settle();
        self.picked = picked;
        self.offer = offer;
        self.sleep();
        self.state.close();
    }
}
