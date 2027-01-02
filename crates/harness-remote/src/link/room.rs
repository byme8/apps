use std::collections::HashSet;
use std::convert::Infallible;
use std::net::IpAddr;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Mutex, MutexGuard, PoisonError};

use flume::Receiver;

use super::connections::{Connection, Connections, Stage};
use super::outbox::{Put, Queue, outbox};
use crate::seal::{
    Address, Answer, BadLink, DeviceKey, Invitation, Invitations, Moment, PublicKey, Session,
    Unproven, answer,
};
use crate::wire::{self, FromClient, FromHost, Hello, Versions, Welcome};

static LAST_NUMBER: AtomicU64 = AtomicU64::new(0);

struct Inside {
    paired: HashSet<PublicKey>,
    invitations: Invitations,
    connections: Connections,
}

pub struct Room {
    welcome: Welcome,
    inside: Mutex<Inside>,
}

pub enum Entry {
    Live,
    Asking(Receiver<()>),
    Outdated(String),
}

pub struct Proven {
    pub session: Session,
    pub key: PublicKey,
    pub hello: Hello,
    pub queue: Queue,
    pub entry: Entry,
}

impl Room {
    pub fn new(welcome: Welcome, paired: HashSet<PublicKey>) -> Self {
        let inside = Inside {
            paired,
            invitations: Invitations::default(),
            connections: Connections::default(),
        };
        Self {
            welcome,
            inside: Mutex::new(inside),
        }
    }

    fn lock(&self) -> MutexGuard<'_, Inside> {
        self.inside.lock().unwrap_or_else(PoisonError::into_inner)
    }

    pub fn admit(&self, from: IpAddr) -> (u64, Receiver<Infallible>) {
        let number = LAST_NUMBER.fetch_add(1, Ordering::Relaxed) + 1;
        let (stop, stopped) = flume::bounded(0);
        let connection = Connection::new(from, stop);
        self.lock().connections.admit(number, connection);
        (number, stopped)
    }

    pub fn leave(&self, number: u64) {
        self.lock().connections.end(number);
    }

    pub fn clear(&self) {
        let mut inside = self.lock();
        inside.invitations.withdraw();
        inside.connections.clear();
    }

    pub fn answer(&self, number: u64, own: &DeviceKey, first: &[u8]) -> Option<(Answer, bool)> {
        let now = Moment::now();
        let inside = &mut *self.lock();
        inside.connections.get(number)?;
        let paired = &inside.paired;
        let was_open = inside.invitations.is_open(now);
        let is_paired = |key: &PublicKey| paired.contains(key);
        let answer = answer(own, first, &mut inside.invitations, now, is_paired).ok()?;
        let is_used = was_open && !inside.invitations.is_open(now);
        Some((answer, is_used))
    }

    pub fn prove(&self, number: u64, unproven: Unproven, frame: &[u8]) -> Option<Proven> {
        let inside = &mut *self.lock();
        inside.connections.get(number)?;
        let paired = &inside.paired;
        let (session, caller, message) = unproven
            .prove(frame, &inside.invitations, |caller| {
                caller.is_new || paired.contains(&caller.key)
            })
            .ok()?;
        let key = caller.key;
        let FromClient::Hello(hello) = wire::read(&message).ok()? else {
            return None;
        };
        let (outbox, queue) = outbox();
        let entry = if let Err(outdated) = Versions::OURS.agree(hello.versions) {
            outbox.put(&FromHost::Welcome(self.welcome.clone()));
            inside.connections.get(number)?.stage = Stage::Closing;
            Entry::Outdated(outdated.sentence(&self.welcome.name, &hello.name))
        } else if inside.paired.contains(&key) {
            outbox.put(&FromHost::Welcome(self.welcome.clone()));
            inside
                .connections
                .take_place(number, &key, Stage::Live { key, outbox });
            Entry::Live
        } else {
            let (allowed, answer) = flume::bounded(1);
            let asking = Stage::Asking {
                key,
                outbox,
                allowed,
            };
            inside.connections.take_place(number, &key, asking);
            Entry::Asking(answer)
        };
        Some(Proven {
            session,
            key,
            hello,
            queue,
            entry,
        })
    }

    pub fn let_in(&self, question: u64) -> bool {
        let inside = &mut *self.lock();
        let Some(connection) = inside.connections.get(question) else {
            return false;
        };
        let Stage::Asking {
            key,
            outbox,
            allowed,
        } = &connection.stage
        else {
            return false;
        };
        let (key, outbox) = (*key, outbox.clone());
        if allowed.try_send(()).is_err() {
            return false;
        }
        outbox.put(&FromHost::Welcome(self.welcome.clone()));
        inside.paired.insert(key);
        inside
            .connections
            .take_place(question, &key, Stage::Live { key, outbox });
        true
    }

    pub fn turn_away(&self, question: u64) -> bool {
        let mut inside = self.lock();
        let Some(connection) = inside.connections.get(question) else {
            return false;
        };
        let Stage::Asking { outbox, .. } = &connection.stage else {
            return false;
        };
        outbox.put(&FromHost::NotLetIn {});
        connection.stage = Stage::Closing;
        true
    }

    pub fn send(&self, link: u64, message: &FromHost) -> bool {
        let outbox = match self.lock().connections.get(link).map(|c| &c.stage) {
            Some(Stage::Live { outbox, .. }) => outbox.clone(),
            _ => return false,
        };
        let put = outbox.put(message);
        if put == Put::Full {
            self.leave(link);
        }
        put == Put::Waiting
    }

    pub fn waiting(&self, link: u64) -> usize {
        match self.lock().connections.get(link).map(|c| &c.stage) {
            Some(Stage::Live { outbox, .. }) => outbox.waiting(),
            _ => 0,
        }
    }

    pub fn unpair(&self, key: &PublicKey) {
        let mut inside = self.lock();
        inside.paired.remove(key);
        inside.connections.end_all_of(key);
    }

    pub fn invite(&self, own: &DeviceKey, at: Vec<Address>) -> Result<Invitation, BadLink> {
        self.lock().invitations.open(own, at, Moment::now())
    }

    pub fn withdraw(&self) {
        self.lock().invitations.withdraw();
    }

    pub fn is_inviting(&self) -> bool {
        self.lock().invitations.is_open(Moment::now())
    }
}
