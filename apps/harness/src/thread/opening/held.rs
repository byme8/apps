use crate::thread::Thread;
use crate::thread::context::Context;
use crate::thread::message::{Message, MessageId, Outgoing, random_uuid};
use crate::thread::resting::Rest;
use crate::thread::state::State;
use crate::thread::steering::InFlight;
use crate::thread::topics::{SmallRequest, Step, Told};
use crate::thread::transcript::Delivery;

pub enum Sent {
    Now(Outgoing),
    Ask(SmallRequest),
    Held,
}

pub struct Carried {
    pub(in crate::thread) text: String,
    pub(in crate::thread) told: Vec<Told>,
    pub(in crate::thread) note: Option<u64>,
}

impl Carried {
    fn of(context: &Context, agent: &str) -> Self {
        Self {
            text: context.note(agent),
            told: context.told.clone(),
            note: None,
        }
    }
}

impl Thread {
    pub fn is_held(&self) -> bool {
        self.sent.as_ref().is_some_and(|sent| sent.is_held)
    }

    pub fn held_outside_box(&self) -> Option<&Message> {
        let held = self.sent.as_ref().filter(|sent| sent.is_held)?;
        Some(&held.outgoing.message).filter(|message| message.stays_out_of_box())
    }

    pub fn held_agent_message(&self) -> Option<&Message> {
        let held = self.held_outside_box();
        held.filter(|message| message.from.is_some())
    }

    pub fn is_busy(&self) -> bool {
        self.in_turn() || self.is_held() || self.works_behind()
    }

    pub fn can_send(&self) -> bool {
        let is_starting = matches!(self.state, State::Closed | State::Loading);
        let has_mode = self.mode_due().is_none();
        has_mode && !self.is_held() && (self.takes_message() || is_starting)
    }

    pub(in crate::thread) fn outgoing(&mut self, message: Message) -> Outgoing {
        self.counted += 1;
        Outgoing {
            id: MessageId(self.counted),
            uuid: random_uuid(),
            message,
            context: None,
        }
    }

    pub fn send(&mut self, message: Message) -> Option<Sent> {
        self.put_down(message)?;
        if self.is_held() {
            return Some(Sent::Held);
        }
        self.depart()
    }

    pub fn send_by_hand(&mut self, message: Message) -> Option<Outgoing> {
        if !self.takes_message() {
            return None;
        }
        self.put_down(message)?;
        self.owes_context = self.is_context_due();
        self.leave(None)
    }

    fn put_down(&mut self, message: Message) -> Option<()> {
        if message.is_blank() || !self.can_send() {
            return None;
        }
        self.stopping = false;
        self.rest = Rest::None;
        self.options.forget_problem();
        let outgoing = self.outgoing(message);
        self.transcript.say(&outgoing, Delivery::Waiting);
        if self.steering.steered.is_empty() {
            self.queue.settle();
        }
        self.sent = Some(InFlight::new(outgoing, !self.takes_message()));
        Some(())
    }

    pub fn release(&mut self) -> Option<Sent> {
        if !self.takes_message() || !self.is_held() || self.preparing().is_some() {
            return None;
        }
        self.depart()
    }

    fn depart(&mut self) -> Option<Sent> {
        match self.prepare() {
            Step::Ask(request) => Some(Sent::Ask(request)),
            Step::Leave(context) => {
                let is_clearing = self.is_clearing();
                self.owes_context = is_clearing && self.is_context_due();
                if !is_clearing {
                    self.carry_notes();
                    self.carry_brief();
                }
                self.leave(context).map(Sent::Now)
            }
        }
    }

    fn leave(&mut self, context: Option<Context>) -> Option<Outgoing> {
        let sent = self.sent.as_mut()?;
        sent.is_held = false;
        sent.run = None;
        let carried = context.as_ref();
        sent.carried = carried.map(|context| Carried::of(context, &self.agent));
        let outgoing = Outgoing {
            context,
            ..sent.outgoing.clone()
        };
        self.start_turn(&outgoing.uuid);
        Some(outgoing)
    }

    pub(in crate::thread) fn start_turn(&mut self, uuid: &str) {
        self.state.send();
        if self.has_requests() {
            self.state.wait();
        }
        self.sends(uuid);
        self.message_left();
    }

    pub fn give_up_held(&mut self) -> Option<Message> {
        let held = self.sent.take_if(|sent| sent.is_held)?;
        self.transcript.withdraw(held.outgoing.id);
        self.queue.hold();
        Some(held.outgoing.message)
    }
}
