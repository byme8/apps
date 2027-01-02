use super::DialogKind;
use crate::desk::talk::Talk;
use crate::desk::windows::Next;
use crate::desk::{Desk, WindowName};
use crate::list::words::{Asked, Below, Named};
use crate::thread::ThreadId;

#[derive(Clone, Copy)]
struct Cost {
    thread: ThreadId,
    working: bool,
    unsent: bool,
}

impl Cost {
    fn covers(self, now: Self) -> bool {
        (self.working || !now.working) && (self.unsent || !now.unsent)
    }
}

pub struct Agreed {
    root: Cost,
    below: Vec<Cost>,
    is_only_this: bool,
}

impl Agreed {
    pub fn only_this(mut self) -> Self {
        self.below.clear();
        self.is_only_this = true;
        self
    }

    fn threads(&self) -> impl Iterator<Item = ThreadId> {
        std::iter::once(&self.root)
            .chain(&self.below)
            .map(|cost| cost.thread)
    }

    fn covers(&self, now: Cost) -> bool {
        let mut named = std::iter::once(&self.root).chain(&self.below);
        named.any(|named| named.thread == now.thread && named.covers(now))
    }
}

impl Desk {
    fn cost_of(&self, thread: ThreadId) -> Cost {
        let talk = self.talks.get(&thread);
        Cost {
            thread,
            working: talk.is_some_and(|talk| talk.thread.is_busy())
                || self.background.works(thread),
            unsent: self.holds_text(thread),
        }
    }

    fn costs_below(&self, thread: ThreadId) -> Vec<Cost> {
        let below = self.store.saved().below(thread).into_iter();
        below.map(|below| self.cost_of(below)).collect()
    }

    fn told_below(&self, cost: Cost) -> Option<Below> {
        let record = self.store.thread(cost.thread)?;
        Some(Below {
            thread: Named::of(record),
            working: cost.working,
            unsent: cost.unsent,
            settled: record.is_settled(),
        })
    }

    fn removal_of(&self, agreed: &Agreed) -> Option<Asked> {
        let record = self.store.thread(agreed.root.thread)?;
        let Cost {
            working, unsent, ..
        } = agreed.root;
        if !record.started && unsent {
            return Some(Asked::DiscardDraft);
        }
        let thread = Named::of(record);
        if !agreed.below.is_empty() {
            let below = agreed.below.iter();
            let below = below.filter_map(|cost| self.told_below(*cost)).collect();
            return Some(Asked::RemoveTree {
                thread,
                working,
                unsent,
                below,
            });
        }
        (working || unsent).then_some(Asked::Remove {
            thread,
            working,
            unsent,
        })
    }

    pub(in crate::desk) fn ask_to_remove(&mut self, name: WindowName, thread: ThreadId) {
        let record = self.store.thread(thread);
        if self.is_asking(name) || record.is_none_or(|record| record.is_main) {
            return;
        }
        let agreed = Agreed {
            root: self.cost_of(thread),
            below: self.costs_below(thread),
            is_only_this: false,
        };
        match self.removal_of(&agreed) {
            Some(asked) => self.ask(name, DialogKind::Remove(agreed), |number| {
                asked.dialog(number)
            }),
            None => self.remove_soon(name, agreed),
        }
    }

    pub(super) fn remove_soon(&mut self, name: WindowName, agreed: Agreed) {
        if agreed.threads().any(|thread| self.is_open(thread)) {
            self.flush(name, Next::Remove(agreed));
        } else {
            self.remove_agreed(name, agreed);
        }
    }

    pub(in crate::desk) fn remove_agreed(&mut self, name: WindowName, agreed: Agreed) {
        let root = agreed.root.thread;
        if self.store.thread(root).is_none() {
            return;
        }
        let mut now = vec![self.cost_of(root)];
        if !agreed.is_only_this {
            now.extend(self.costs_below(root));
        }
        if now.iter().all(|cost| agreed.covers(*cost)) {
            let threads: Vec<ThreadId> = now.iter().map(|cost| cost.thread).collect();
            self.remove(&threads);
        } else {
            self.ask_to_remove(name, root);
        }
    }

    pub(in crate::desk) fn remove(&mut self, threads: &[ThreadId]) {
        for thread in threads {
            self.save_unsent(*thread);
            self.end_terminal(*thread);
            self.end_background(*thread);
            self.forget_side_panel(*thread);
            self.limits_of_removed(*thread);
            if let Some(talk) = self.talks.get_mut(thread) {
                talk.save();
                talk.stop();
                Talk::close(talk);
            }
            self.forget(*thread);
        }
        self.keep_titles(threads);
        for thread in threads.iter().rev() {
            self.store.remove(*thread);
        }
        self.leave_threads(threads);
    }
}
