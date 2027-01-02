use std::collections::{BTreeMap, HashSet, VecDeque};

use harness_remote::seal::PublicKey;
use harness_remote::wire::{ActResult, Id};

use crate::thread::ThreadId;

const RESULTS_KEPT: usize = 256;
const MOST_IDS: usize = 20_000;
const MOST_WAITING: usize = 16;

#[derive(Default)]
struct OfDevice {
    seen: HashSet<Id>,
    ended: VecDeque<(Id, ActResult)>,
}

pub struct Waits {
    pub key: PublicKey,
    pub id: Id,
    pub thread: ThreadId,
    pub text: String,
}

#[derive(Debug, PartialEq, Eq)]
pub enum Known {
    New,
    Waits,
    Ended(ActResult),
    Forgotten,
    TooMany,
}

#[derive(Default)]
pub struct Acts {
    devices: BTreeMap<PublicKey, OfDevice>,
    waiting: Vec<Waits>,
}

impl Acts {
    pub fn known(&self, key: &PublicKey, id: &Id) -> Known {
        let Some(device) = self.devices.get(key) else {
            return Known::New;
        };
        let mut waiting = self.waiting.iter();
        if waiting.any(|waits| waits.key == *key && waits.id == *id) {
            return Known::Waits;
        }
        if let Some((_, result)) = device.ended.iter().find(|(ended, _)| ended == id) {
            return Known::Ended(result.clone());
        }
        if device.seen.contains(id) {
            Known::Forgotten
        } else if device.seen.len() >= MOST_IDS {
            Known::TooMany
        } else {
            Known::New
        }
    }

    pub fn has_room(&self, key: &PublicKey) -> bool {
        let own = self.waiting.iter().filter(|waits| waits.key == *key);
        own.count() < MOST_WAITING
    }

    pub fn wait(&mut self, waits: Waits) {
        let device = self.devices.entry(waits.key).or_default();
        device.seen.insert(waits.id.clone());
        self.waiting.push(waits);
    }

    pub fn end(&mut self, key: PublicKey, id: Id, result: ActResult) {
        let device = self.devices.entry(key).or_default();
        device.seen.insert(id.clone());
        device.ended.push_back((id, result));
        if device.ended.len() > RESULTS_KEPT {
            device.ended.pop_front();
        }
    }

    pub fn has_waiting_in(&self, thread: ThreadId) -> bool {
        self.waiting.iter().any(|waits| waits.thread == thread)
    }

    pub fn take_waiting_in(&mut self, thread: ThreadId) -> Vec<Waits> {
        self.take_waiting(|waits| waits.thread == thread)
    }

    pub fn take_waiting(&mut self, is_taken: impl Fn(&Waits) -> bool) -> Vec<Waits> {
        let waiting = std::mem::take(&mut self.waiting);
        let (taken, rest) = waiting.into_iter().partition(is_taken);
        self.waiting = rest;
        taken
    }

    pub fn refuse_all_waiting(&mut self, why: &str) {
        for waits in std::mem::take(&mut self.waiting) {
            let why = why.to_string();
            self.end(waits.key, waits.id, ActResult::Refused { why });
        }
    }
}
