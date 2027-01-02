mod asking;
mod placing;

use std::cmp::Reverse;
use std::collections::{BTreeMap, BTreeSet};
use std::time::Duration;

use crate::desk::Desk;
use crate::desk::talk::Talk;
use crate::desk::timers::Purpose;
use crate::server::ServerState;
use crate::server::command::Command;
use crate::server::small::SmallPurpose;
use crate::store::record::Record;
use crate::store::standing::Standing;
use crate::thread::ThreadId;
use crate::thread::ending::{Course, End};

const SLOTS: usize = 2;
const LONGEST: Duration = Duration::from_secs(60);

struct Slot {
    number: u64,
    harness: String,
    entries: Vec<String>,
    shown: usize,
    is_asked: bool,
}

#[derive(Default)]
pub struct Sorting {
    running: BTreeMap<ThreadId, Slot>,
    fresh: BTreeSet<ThreadId>,
    tried: BTreeSet<ThreadId>,
    paused: BTreeSet<String>,
    counted: u64,
    seen: Option<u64>,
}

impl Sorting {
    fn number(&mut self) -> u64 {
        self.counted += 1;
        self.counted
    }

    fn slot(&mut self, thread: ThreadId, number: u64) -> Option<&mut Slot> {
        let slot = self.running.get_mut(&thread)?;
        (slot.number == number).then_some(slot)
    }

    pub fn wake(&mut self) {
        self.seen = None;
    }

    pub fn try_again(&mut self) {
        self.tried.clear();
        self.paused.clear();
        self.wake();
    }
}

impl Desk {
    fn is_due(&self, record: &Record) -> bool {
        let is_on = self.store.saved().apparatus.is_on && self.leaving.is_none();
        let is_unsorted = record.standing == Standing::Reply && record.placing.placed_by.is_none();
        is_on && is_unsorted && record.is_listed() && record.has_talked
    }

    fn can_go(&self, record: &Record) -> bool {
        if self.sorting.tried.contains(&record.id) || self.sorting.paused.contains(&record.harness)
        {
            return false;
        }
        let mut harnesses = self.harnesses.iter();
        let harness = harnesses.find(|harness| harness.id == record.harness);
        let has_model =
            harness.is_some_and(|harness| harness.is_ready() && harness.small_room.is_some());
        let goes_on = self.talks.get(&record.id).is_some_and(Talk::sends_itself);
        has_model && self.server == ServerState::Running && !goes_on
    }

    pub(super) fn is_being_sorted(&self, record: &Record) -> bool {
        self.sorting.fresh.contains(&record.id) && self.is_due(record) && self.can_go(record)
    }

    pub(super) fn turned_for_sorting(&mut self, thread: ThreadId, course: &Course) {
        if *course == Course::Rests {
            return;
        }
        self.stop_sorting(thread);
        self.sorting.fresh.remove(&thread);
        self.sorting.tried.remove(&thread);
        if !matches!(course, Course::Ended(End::Replied(_))) {
            return;
        }
        if let Some(record) = self.store.thread(thread) {
            let has_paused = self.sorting.paused.remove(&record.harness);
            if self.store.saved().apparatus.is_on {
                self.sorting.fresh.insert(thread);
            }
            if has_paused {
                self.list_is_old();
            }
        }
    }

    pub(in crate::desk) fn sort(&mut self) {
        let version = self.store.version();
        if !self.store.is_listed() || self.sorting.seen == Some(version) {
            return;
        }
        let threads = self.store.saved().threads.iter();
        let due: BTreeSet<ThreadId> = threads
            .filter(|record| self.is_due(record))
            .map(|record| record.id)
            .collect();
        let running = self.sorting.running.keys().copied();
        let old: Vec<ThreadId> = running.filter(|thread| !due.contains(thread)).collect();
        for thread in old {
            self.stop_sorting(thread);
        }
        self.sorting.fresh.retain(|thread| due.contains(thread));
        self.fill_slots(&due);
        self.sorting.seen = Some(version);
    }

    fn fill_slots(&mut self, due: &BTreeSet<ThreadId>) {
        let free = SLOTS.saturating_sub(self.sorting.running.len());
        if free == 0 {
            return;
        }
        let threads = self.store.saved().threads.iter();
        let mut next: Vec<&Record> = threads
            .filter(|record| due.contains(&record.id))
            .filter(|record| !self.sorting.running.contains_key(&record.id))
            .filter(|record| self.can_go(record))
            .collect();
        next.sort_by_key(|record| Reverse((record.used, record.id.0)));
        let next: Vec<ThreadId> = next
            .into_iter()
            .take(free)
            .map(|record| record.id)
            .collect();
        for thread in next {
            self.begin_sorting(thread);
        }
    }

    fn stop_sorting(&mut self, thread: ThreadId) {
        let Some(slot) = self.sorting.running.remove(&thread) else {
            return;
        };
        self.timers.clear(Purpose::Sorting(thread));
        self.sorting.wake();
        if let Some(connection) = self.connection.as_ref().filter(|_| slot.is_asked) {
            connection.send(Command::StopSmall {
                thread,
                purpose: SmallPurpose::Sorting,
            });
        }
    }

    pub(in crate::desk) fn give_up_sorting(&mut self, thread: ThreadId) {
        self.stop_sorting(thread);
        self.sorting.tried.insert(thread);
        self.list_is_old();
    }

    pub(in crate::desk) fn sorting_cut_off(&mut self) {
        let running: Vec<ThreadId> = self.sorting.running.keys().copied().collect();
        for thread in running {
            self.give_up_sorting(thread);
        }
        self.sorting.wake();
        self.list_is_old();
    }
}
