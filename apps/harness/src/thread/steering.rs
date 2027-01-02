use super::Thread;
use super::context::apparatus::Brief;
use super::context::group_notes::CarriedNotes;
use super::message::{Message, MessageId, Outgoing, SendMode};
use super::opening::held::Carried;
use super::queue::Queue;
use super::topics::Run;
use super::transcript::{Delivery, Speaker};

pub struct InFlight {
    pub outgoing: Outgoing,
    pub is_taken: bool,
    pub(super) is_held: bool,
    pub(super) carried: Option<Carried>,
    pub(super) notes: Option<CarriedNotes>,
    pub(super) brief: Option<Brief>,
    pub(super) run: Option<Run>,
    is_late: bool,
}

impl InFlight {
    pub fn new(outgoing: Outgoing, is_held: bool) -> Self {
        Self {
            outgoing,
            is_taken: false,
            is_held,
            carried: None,
            notes: None,
            brief: None,
            run: None,
            is_late: false,
        }
    }
}

#[derive(Default)]
pub struct Steering {
    pub(super) steered: Vec<InFlight>,
    mode: SendMode,
    is_offered: bool,
}

impl Thread {
    pub fn queue(&self) -> &Queue {
        &self.queue
    }

    pub fn queue_mut(&mut self) -> &mut Queue {
        &mut self.queue
    }

    pub fn remove_queued(&mut self, at: usize) -> Option<Message> {
        let uuid = self.queue.ids().nth(at).flatten();
        let removed = self.queue.remove(at)?;
        self.take_out(uuid);
        Some(removed)
    }

    pub fn keep_queued(&mut self, text: &str) {
        let edited = self.queue.editing();
        let uuid = edited.and_then(|at| self.queue.ids().nth(at).flatten());
        self.queue.keep(text);
        let uuid = uuid.filter(|uuid| !self.queue.ids().flatten().any(|kept| kept == *uuid));
        self.take_out(uuid);
    }

    fn take_out(&mut self, uuid: Option<String>) {
        if let Some(uuid) = uuid {
            self.transcript.withdraw_aside(&uuid);
            self.taken_out.push(uuid);
        }
    }

    pub fn unsettled(&self) -> impl Iterator<Item = &Outgoing> {
        self.steering.steered.iter().map(|sent| &sent.outgoing)
    }

    pub fn set_send_mode(&mut self, mode: SendMode) {
        self.steering.mode = mode;
    }

    pub fn offer_steering(&mut self, is_offered: bool) {
        self.steering.is_offered = is_offered;
    }

    pub fn send_mode(&self) -> SendMode {
        self.steering.mode
    }

    pub fn offers_steering(&self) -> bool {
        self.steering.is_offered
    }

    pub fn can_steer(&self) -> bool {
        let is_open = self.in_turn() && !self.stopping && !self.is_compacting_at_rest();
        self.steering.is_offered && is_open && !self.is_at_break()
    }

    pub fn mode_now(&self) -> SendMode {
        if self.can_steer() {
            self.steering.mode
        } else {
            SendMode::Queue
        }
    }

    pub fn steer(&mut self, message: Message) -> Option<Outgoing> {
        if message.is_blank() || !self.can_steer() {
            return None;
        }
        let notes = self.notes_to_steer(&message);
        let brief = self.brief_to_steer(&message);
        let outgoing = self.outgoing(message);
        self.transcript.say(&outgoing, Delivery::Steered);
        self.sends(&outgoing.uuid);
        self.steering.steered.push(InFlight {
            notes,
            brief,
            ..InFlight::new(outgoing.clone(), false)
        });
        Some(outgoing)
    }

    pub fn can_send_next(&self) -> bool {
        self.can_send() && self.steering.steered.is_empty() && self.queue.has_ready()
    }

    pub fn take_waiting(&mut self) -> Option<Message> {
        if !self.can_send_next() {
            return None;
        }
        self.queue.take_first()
    }

    pub fn taken(&mut self, id: MessageId) {
        let sent = self.sent.as_ref();
        if sent.is_some_and(|sent| sent.outgoing.id == id) {
            self.transcript.deliver(id);
        }
        self.notes_taken(id);
        self.brief_taken(id);
        if let Some(sent) = self.sent.as_mut().filter(|sent| sent.outgoing.id == id) {
            sent.is_taken = true;
            if let Some(carried) = &mut sent.carried {
                let text = std::mem::take(&mut carried.text);
                let note = self.transcript.remark(Speaker::Context, text);
                self.topics.tell(note, std::mem::take(&mut carried.told));
                carried.note = Some(note);
            }
        }
        let steered = &mut self.steering.steered;
        let Some(at) = steered.iter().position(|sent| sent.outgoing.id == id) else {
            return;
        };
        steered[at].is_taken = true;
        if steered[at].is_late {
            steered.remove(at);
            self.transcript.deliver(id);
        }
    }

    pub(super) fn steer_refused(&mut self, id: MessageId, problem: Option<String>) {
        let steered = &mut self.steering.steered;
        let Some(at) = steered.iter().position(|sent| sent.outgoing.id == id) else {
            return;
        };
        let refused = steered.remove(at);
        self.put_back(vec![refused]);
        if let Some(problem) = problem {
            self.queue.hold();
            self.transcript
                .note(format!("The message was not steered: {problem}"));
        }
    }

    pub(super) fn go_on_with(&mut self, unread: &[MessageId]) {
        self.sent = None;
        let steered = std::mem::take(&mut self.steering.steered);
        let (read, rest): (Vec<_>, Vec<_>) = steered
            .into_iter()
            .partition(|sent| sent.is_taken && !unread.contains(&sent.outgoing.id));
        self.steering.steered = rest;
        self.settle(&read);
    }

    pub(super) fn settle_steered(&mut self, unread: &[MessageId], holds: bool) {
        let steered = std::mem::take(&mut self.steering.steered);
        let (returned, rest): (Vec<_>, Vec<_>) = steered
            .into_iter()
            .partition(|sent| unread.contains(&sent.outgoing.id));
        let (read, late): (Vec<_>, Vec<_>) = rest.into_iter().partition(|sent| sent.is_taken);
        self.settle(&read);
        self.steering.steered = late
            .into_iter()
            .map(|sent| InFlight {
                is_late: true,
                ..sent
            })
            .collect();
        if holds || !returned.is_empty() {
            self.queue.hold();
        }
        self.put_back(returned);
    }

    fn settle(&mut self, read: &[InFlight]) {
        for sent in read {
            self.transcript.deliver(sent.outgoing.id);
        }
    }

    pub(super) fn take_back_steered(&mut self) {
        let steered = std::mem::take(&mut self.steering.steered);
        self.doubt_steered_notes(&steered);
        self.take_back_briefs(&steered);
        for sent in steered {
            let Outgoing {
                id, uuid, message, ..
            } = sent.outgoing;
            self.keep_taken_back(&uuid, sent.brief);
            self.transcript.set_aside(id);
            self.queue.put_back(id, message, Some(uuid));
        }
        self.queue.hold();
    }

    fn put_back(&mut self, returned: Vec<InFlight>) {
        self.take_back_notes(&returned);
        self.take_back_briefs(&returned);
        for sent in returned {
            let Outgoing { id, message, .. } = sent.outgoing;
            self.transcript.withdraw(id);
            self.queue.put_back(id, message, None);
        }
    }
}
