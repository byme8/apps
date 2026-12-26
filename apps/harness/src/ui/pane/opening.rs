use gpui::Context;

use super::Pane;
use crate::harness::{Harness, NotReady};
use crate::server::command::Command;
use crate::server::connection::Connection;
use crate::server::event::Event;
use crate::thread::UNKNOWN_AGENT;
use crate::thread::opening::Picked;
use crate::thread::opening::modes::ModeRules;
use crate::thread::state::{Problem, State};

#[derive(Default)]
pub struct Awaited {
    openings: usize,
}

impl Awaited {
    fn add(&mut self) {
        self.openings += 1;
    }

    pub fn takes(&mut self, event: &Event) -> bool {
        match event {
            Event::Opening { .. } => {
                self.openings = self.openings.saturating_sub(1);
                false
            }
            Event::Closed { .. } => true,
            _ => self.openings == 0,
        }
    }
}

impl Pane {
    pub fn set_connection(&mut self, connection: Option<Connection>, cx: &mut Context<Self>) {
        if connection.is_none() {
            self.asked = false;
            self.awaited = Awaited::default();
        }
        self.connection = connection;
        self.begin(cx);
    }

    pub fn set_harness(&mut self, harness: Option<Harness>, cx: &mut Context<Self>) {
        let agent = harness.as_ref().map_or(UNKNOWN_AGENT, |h| &h.name);
        self.thread.address(agent);
        self.composer.address(agent, cx);
        let has_steering = harness.as_ref().is_some_and(|harness| harness.steering);
        self.thread.offer_steering(has_steering);
        let small_room = harness.as_ref().and_then(|harness| harness.small_room);
        self.thread.offer_small(small_room);
        let own = self.thread.harness();
        if let Some(harness) = harness.as_ref().filter(|harness| harness.id != own) {
            self.thread.belong_to(&harness.id);
            self.read_offer(cx);
        }
        self.harness = harness;
        let was_not_ready = matches!(self.thread.state(), State::Failed(Problem::NotReady(_)));
        if was_not_ready && self.harness.is_some() {
            self.thread.retry();
            self.asked = false;
        }
        self.begin(cx);
        cx.notify();
    }

    pub fn mind_modes(&mut self, default: Option<String>, is_from_agent: bool) {
        let harness = self.harness.as_ref();
        self.thread.mind_modes(ModeRules {
            known: harness.map(|h| h.modes.clone()).unwrap_or_default(),
            asking: harness.map(|h| h.asking_mode.clone()).unwrap_or_default(),
            default,
            is_from_agent,
        });
    }

    pub fn want(&mut self, picked: Picked) {
        self.thread.wants(picked);
    }

    pub fn not_ready(&mut self, reason: NotReady, cx: &mut Context<Self>) {
        self.by_hand = None;
        if let Some(message) = self.thread.not_ready(reason) {
            self.give_back(message, cx);
        }
        cx.notify();
    }

    pub(super) fn open_anew(&mut self, cx: &mut Context<Self>) {
        self.asked = false;
        self.begin(cx);
    }

    pub fn close(&mut self, cx: &mut Context<Self>) {
        self.give_up_held(cx);
        if self.thread.close() {
            self.command(Command::Close {
                thread: self.thread.id,
            });
            if self.connection.is_some() {
                self.thread.wait_for_end();
            }
            self.save(cx);
            cx.notify();
        }
    }

    pub(super) fn begin(&mut self, cx: &mut Context<Self>) {
        let waits = self.asked || self.thread.is_closing();
        if waits || *self.thread.state() != State::Loading {
            return;
        }
        let (Some(connection), Some(harness)) = (&self.connection, &self.harness) else {
            return;
        };
        if let Some(reason) = harness.problem() {
            self.not_ready(reason, cx);
            return;
        }
        let (thread, folder) = (self.thread.id, self.folder.clone());
        let harness = harness.id.clone();
        connection.send(match self.thread.resuming() {
            Some(session) => Command::Resume {
                thread,
                harness,
                folder,
                session: session.id.clone(),
                mark: session.mark.clone(),
                sent: session.sent.clone(),
            },
            None => Command::Create {
                thread,
                harness,
                folder,
            },
        });
        self.awaited.add();
        self.asked = true;
    }
}
