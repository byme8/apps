use std::sync::atomic::{AtomicU64, Ordering};

use super::{Talk, Told};
use crate::desk::{Note, aside};
use crate::harness::{Harness, NotReady};
use crate::server::command::Command;
use crate::server::connection::Connection;
use crate::server::event::Event;
use crate::thread::UNKNOWN_AGENT;
use crate::thread::opening::Picked;
use crate::thread::opening::offer::Offer;
use crate::thread::state::{Problem, State};

static OPENINGS: AtomicU64 = AtomicU64::new(0);

#[derive(Default)]
pub struct Awaited {
    openings: usize,
    present: Option<u64>,
}

impl Awaited {
    fn add(&mut self) {
        self.openings += 1;
    }

    pub fn takes(&mut self, event: &Event) -> bool {
        match event {
            Event::Opening { .. } => {
                self.openings = self.openings.saturating_sub(1);
                self.present = Some(OPENINGS.fetch_add(1, Ordering::Relaxed) + 1);
                false
            }
            Event::Closed { .. } => true,
            _ => self.openings == 0,
        }
    }
}

impl Talk {
    pub fn opening(&self) -> Option<u64> {
        self.awaited.present
    }

    pub fn set_connection(&mut self, connection: Option<Connection>) {
        if connection.is_none() {
            self.asked = false;
            self.awaited = Awaited::default();
        }
        self.connection = connection;
        self.begin();
    }

    pub fn set_harness(&mut self, harness: Option<Harness>) {
        let agent = harness.as_ref().map_or(UNKNOWN_AGENT, |h| &h.name);
        self.thread.address(agent);
        let has_steering = harness.as_ref().is_some_and(|harness| harness.steering);
        self.thread.offer_steering(has_steering);
        let small_room = harness.as_ref().and_then(|harness| harness.small_room);
        self.thread.offer_small(small_room);
        let modes = harness.as_ref().map(|harness| harness.modes.clone());
        self.thread.know_modes(modes.unwrap_or_default());
        let own = self.thread.harness();
        if let Some(harness) = harness.as_ref().filter(|harness| harness.id != own) {
            self.thread.belong_to(&harness.id);
            if !self.thread.connected() {
                self.read_offer_of(&harness.id);
            }
        }
        self.harness = harness;
        let was_not_ready = matches!(self.thread.state(), State::Failed(Problem::NotReady(_)));
        if was_not_ready && self.harness.is_some() {
            self.thread.retry();
            self.asked = false;
        }
        self.begin();
    }

    pub fn want(&mut self, picked: Picked) {
        self.thread.wants(picked);
    }

    pub fn not_ready(&mut self, reason: NotReady) {
        self.forget_by_hand();
        if let Some(message) = self.thread.not_ready(reason) {
            self.give_back(message);
        }
    }

    pub(super) fn open_anew(&mut self) {
        self.asked = false;
        self.begin();
    }

    pub(super) fn begin(&mut self) {
        let waits = self.asked || self.is_fork_box || self.thread.is_closing();
        if waits || *self.thread.state() != State::Loading {
            return;
        }
        let (Some(connection), Some(harness)) = (&self.connection, &self.harness) else {
            return;
        };
        if let Some(reason) = harness.problem() {
            self.not_ready(reason);
            return;
        }
        let (thread, folder) = (self.thread.id, self.folder.clone());
        let (harness, symbols) = (harness.id.clone(), self.has_symbols);
        connection.send(match self.thread.resuming() {
            Some(session) => Command::Resume {
                thread,
                harness,
                folder,
                session: session.id.clone(),
                mark: session.mark.clone(),
                sent: session.sent.clone(),
                fork: session.is_to_fork,
                symbols,
            },
            None => Command::Create {
                thread,
                harness,
                folder,
                symbols,
            },
        });
        self.thread.begins_with(symbols);
        self.awaited.add();
        self.asked = true;
    }

    pub(super) fn keep_offer(&mut self) {
        let offer = self.thread.offer();
        if self.thread.connected() && self.kept_offer.as_ref() != Some(offer) {
            let offer = offer.clone();
            self.conversations
                .keep_offer(self.thread.harness(), &self.folder, offer.clone());
            self.kept_offer = Some(offer);
            self.tell(Told::Offered);
        }
    }

    pub fn read_offers(&self) {
        if !self.thread.connected() {
            self.read_offer_of(self.thread.harness());
        }
        for other in self.offers.others() {
            self.read_offer_of(other);
        }
    }

    pub(super) fn read_offer_of(&self, harness: &str) {
        let harness = harness.to_string();
        let reading = self.conversations.read_offer(&harness, &self.folder);
        let (thread, inbox) = (self.thread.id, self.inbox.clone());
        aside("harness-offer", move || {
            if let Ok(Some(offer)) = reading.recv() {
                let _ = inbox.send(Note::Offer {
                    thread,
                    harness,
                    offer,
                });
            }
        });
    }

    pub fn expect(&mut self, harness: &str, offer: Offer) {
        if self.thread.harness() == harness {
            self.thread.expect(offer);
        } else {
            self.offers.keep(harness, offer);
        }
    }
}
