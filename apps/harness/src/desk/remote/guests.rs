use std::collections::{BTreeMap, BTreeSet};

use harness_remote::seal::PublicKey;

use super::reading::viewed::Viewed;
use crate::thread::ThreadId;

const MOST_WAITING: usize = 4 * 1024 * 1024;

struct Guest {
    key: PublicKey,
    watches: bool,
    is_looking: bool,
    is_behind: bool,
    open: Option<Viewed>,
}

#[derive(Default)]
pub struct Guests {
    held: BTreeMap<u64, Guest>,
    left: BTreeSet<ThreadId>,
}

impl Guests {
    pub fn enter(&mut self, link: u64, key: PublicKey) {
        self.leave(link);
        let guest = Guest {
            key,
            watches: false,
            is_looking: false,
            is_behind: false,
            open: None,
        };
        self.held.insert(link, guest);
    }

    pub fn leave(&mut self, link: u64) -> Option<PublicKey> {
        self.close(link);
        self.held.remove(&link).map(|guest| guest.key)
    }

    pub fn forget(&mut self, key: &PublicKey) {
        self.close_all_of(key);
        self.held.retain(|_, guest| guest.key != *key);
    }

    pub fn clear(&mut self) {
        let open = self.held.values().filter_map(|guest| guest.open.as_ref());
        self.left.extend(open.map(|viewed| viewed.thread));
        self.held.clear();
    }

    pub fn key(&self, link: u64) -> Option<PublicKey> {
        self.held.get(&link).map(|guest| guest.key)
    }

    pub fn links_of(&self, key: &PublicKey) -> Vec<u64> {
        let own = self.held.iter().filter(|(_, guest)| guest.key == *key);
        own.map(|(link, _)| *link).collect()
    }

    pub fn watch(&mut self, link: u64) {
        if let Some(guest) = self.held.get_mut(&link) {
            guest.watches = true;
        }
    }

    pub fn has(&self, key: &PublicKey) -> bool {
        self.held.values().any(|guest| guest.key == *key)
    }

    pub fn watching(&self) -> Vec<(u64, PublicKey)> {
        let watching = self.held.iter().filter(|(_, guest)| guest.watches);
        watching.map(|(link, guest)| (*link, guest.key)).collect()
    }

    pub fn open(&mut self, link: u64, thread: ThreadId) {
        self.close(link);
        if let Some(guest) = self.held.get_mut(&link) {
            guest.open = Some(Viewed::new(thread));
        }
    }

    pub fn close(&mut self, link: u64) {
        let guest = self.held.get_mut(&link);
        if let Some(viewed) = guest.and_then(|guest| guest.open.take()) {
            self.left.insert(viewed.thread);
        }
    }

    pub fn close_all_of(&mut self, key: &PublicKey) -> Vec<(u64, ThreadId)> {
        let own = self.held.iter().filter(|(_, guest)| guest.key == *key);
        let own = own.filter_map(|(link, guest)| Some((*link, guest.open.as_ref()?.thread)));
        let own: Vec<_> = own.collect();
        for (link, _) in &own {
            self.close(*link);
        }
        own
    }

    pub fn look(&mut self, link: u64, is_looking: bool) {
        if let Some(guest) = self.held.get_mut(&link) {
            guest.is_looking = is_looking;
        }
    }

    pub fn is_behind(&mut self, link: u64, waiting: usize) -> bool {
        let Some(guest) = self.held.get_mut(&link) else {
            return false;
        };
        if !guest.is_behind {
            guest.is_behind = waiting > MOST_WAITING;
        } else if waiting == 0 {
            guest.is_behind = false;
            guest.open = guest.open.as_ref().map(|viewed| Viewed::new(viewed.thread));
        }
        guest.is_behind
    }

    pub fn looked_at_by(&self, link: u64) -> Option<ThreadId> {
        let guest = self.held.get(&link).filter(|guest| guest.is_looking)?;
        Some(guest.open.as_ref()?.thread)
    }

    pub fn viewed_mut(&mut self, link: u64) -> Option<&mut Viewed> {
        self.held.get_mut(&link)?.open.as_mut()
    }

    pub fn reading(&self) -> Vec<(u64, ThreadId)> {
        let open = self.held.iter();
        open.filter_map(|(link, guest)| Some((*link, guest.open.as_ref()?.thread)))
            .collect()
    }

    pub fn reads(&self, thread: ThreadId) -> bool {
        let mut open = self.held.values().filter_map(|guest| guest.open.as_ref());
        open.any(|viewed| viewed.thread == thread)
    }

    pub fn looks_at(&self, thread: ThreadId) -> bool {
        let mut links = self.held.keys();
        links.any(|link| self.looked_at_by(*link) == Some(thread))
    }

    pub fn take_left(&mut self, is_settled: impl Fn(ThreadId) -> bool) -> BTreeSet<ThreadId> {
        let (settled, waiting) = std::mem::take(&mut self.left)
            .into_iter()
            .partition(|thread| is_settled(*thread));
        self.left = waiting;
        settled
    }
}
