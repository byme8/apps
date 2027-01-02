use std::collections::BTreeMap;
use std::sync::{Arc, Condvar, Mutex, MutexGuard, PoisonError};

use harness_remote::link::HostEvent;
use harness_remote::wire::{Act, FromClient, MOST_TEXT};

const MOST_OF_A_LINK: usize = 8;

type Taken = BTreeMap<u64, usize>;

#[derive(Default)]
struct Inside {
    taken: Mutex<Taken>,
    freed: Condvar,
}

#[derive(Clone, Default)]
pub struct Slots(Arc<Inside>);

pub struct Slot {
    slots: Slots,
    link: u64,
}

impl Slots {
    fn taken(&self) -> MutexGuard<'_, Taken> {
        let taken = self.0.taken.lock();
        taken.unwrap_or_else(PoisonError::into_inner)
    }

    fn wait(&self, link: u64) -> Slot {
        let is_full = |taken: &mut Taken| taken.get(&link).is_some_and(|n| *n >= MOST_OF_A_LINK);
        let waited = self.0.freed.wait_while(self.taken(), is_full);
        let mut taken = waited.unwrap_or_else(PoisonError::into_inner);
        *taken.entry(link).or_default() += 1;
        Slot {
            slots: self.clone(),
            link,
        }
    }

    pub fn wait_for(&self, event: &mut HostEvent) -> Option<Slot> {
        let HostEvent::Said { link, message } = event else {
            return None;
        };
        if let FromClient::Act {
            act: Act::Send { text, .. },
            ..
        } = message
            && text.len() > MOST_TEXT
        {
            *text = " ".repeat(MOST_TEXT + 1);
        }
        Some(self.wait(*link))
    }
}

impl Drop for Slot {
    fn drop(&mut self) {
        let mut taken = self.slots.taken();
        if let Some(count) = taken.get_mut(&self.link) {
            *count -= 1;
            if *count == 0 {
                taken.remove(&self.link);
            }
        }
        drop(taken);
        self.slots.0.freed.notify_all();
    }
}
