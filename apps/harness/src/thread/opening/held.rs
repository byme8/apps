use crate::thread::Thread;
use crate::thread::message::{Message, MessageId, Outgoing, random_uuid};
use crate::thread::state::State;
use crate::thread::steering::InFlight;
use crate::thread::transcript::Delivery;

pub enum Sent {
    Now(Outgoing),
    Held,
}

impl Thread {
    pub fn is_held(&self) -> bool {
        self.sent.as_ref().is_some_and(|sent| sent.is_held)
    }

    pub fn is_busy(&self) -> bool {
        self.in_turn() || self.is_held()
    }

    pub fn can_send(&self) -> bool {
        let is_starting = matches!(self.state, State::Closed | State::Loading);
        self.takes_message() || (is_starting && !self.is_held())
    }

    pub(in crate::thread) fn outgoing(&mut self, message: Message) -> Outgoing {
        self.counted += 1;
        Outgoing {
            id: MessageId(self.counted),
            uuid: random_uuid(),
            message,
        }
    }

    pub fn send(&mut self, message: Message) -> Option<Sent> {
        if message.is_blank() || !self.can_send() {
            return None;
        }
        self.stopping = false;
        self.options.forget_problem();
        let outgoing = self.outgoing(message);
        self.transcript.say(&outgoing, Delivery::Waiting);
        if self.steering.steered.is_empty() {
            self.queue.settle();
        }
        let is_held = !self.takes_message();
        self.sent = Some(InFlight::new(outgoing.clone(), is_held));
        if is_held {
            return Some(Sent::Held);
        }
        self.start_turn(&outgoing.uuid);
        Some(Sent::Now(outgoing))
    }

    pub fn release(&mut self) -> Option<Outgoing> {
        if !self.takes_message() {
            return None;
        }
        let sent = self.sent.as_mut().filter(|sent| sent.is_held)?;
        sent.is_held = false;
        let outgoing = sent.outgoing.clone();
        self.start_turn(&outgoing.uuid);
        Some(outgoing)
    }

    fn start_turn(&mut self, uuid: &str) {
        self.state.send();
        if self.has_requests() {
            self.state.wait();
        }
        self.sends(uuid);
    }

    pub fn give_up_held(&mut self) -> Option<Message> {
        let held = self.sent.take_if(|sent| sent.is_held)?;
        self.transcript.withdraw(held.outgoing.id);
        self.queue.hold();
        Some(held.outgoing.message)
    }
}
