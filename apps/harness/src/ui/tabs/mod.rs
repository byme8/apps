pub mod keys;
pub mod menu;
pub mod view;

use std::cmp::Reverse;

use gpui::ScrollHandle;

use crate::store::record::TabRecord;
use crate::thread::ThreadId;

#[derive(Clone, Debug)]
pub struct ThreadTab {
    pub thread: ThreadId,
    pub pinned: bool,
    pub preview: bool,
    used: u64,
}

#[derive(Default)]
pub struct Tabs {
    list: Vec<ThreadTab>,
    active: Option<usize>,
    scroll: ScrollHandle,
    clock: u64,
}

impl Tabs {
    pub fn restored(records: &[TabRecord], active: Option<ThreadId>) -> Self {
        let mut tabs = Self::default();
        let (pinned, others): (Vec<_>, Vec<_>) = records.iter().partition(|record| record.pinned);
        for record in pinned.into_iter().chain(others) {
            if tabs.find(record.thread).is_some() {
                continue;
            }
            let has_preview = tabs.list.iter().any(|tab| tab.preview);
            tabs.list.push(ThreadTab {
                thread: record.thread,
                pinned: record.pinned,
                preview: record.preview && !record.pinned && !has_preview,
                used: 0,
            });
        }
        let first = active.and_then(|thread| tabs.find(thread)).unwrap_or(0);
        tabs.activate(first);
        tabs
    }

    pub fn records(&self) -> Vec<TabRecord> {
        self.list
            .iter()
            .map(|tab| TabRecord {
                thread: tab.thread,
                pinned: tab.pinned,
                preview: tab.preview,
            })
            .collect()
    }

    pub fn list(&self) -> &[ThreadTab] {
        &self.list
    }

    pub fn find(&self, thread: ThreadId) -> Option<usize> {
        self.list.iter().position(|tab| tab.thread == thread)
    }

    pub fn active(&self) -> Option<ThreadId> {
        let at = self.active?;
        self.list.get(at).map(|tab| tab.thread)
    }

    fn pinned_count(&self) -> usize {
        self.list.iter().filter(|tab| tab.pinned).count()
    }

    pub fn activate(&mut self, at: usize) {
        if let Some(tab) = self.list.get_mut(at) {
            self.clock += 1;
            tab.used = self.clock;
            self.active = Some(at);
            self.scroll.scroll_to_item(at);
        }
    }

    pub fn open(
        &mut self,
        thread: ThreadId,
        preview: bool,
        replaceable: impl Fn(ThreadId) -> bool,
    ) {
        if let Some(at) = self.find(thread) {
            if !preview {
                self.list[at].preview = false;
            }
            self.activate(at);
            return;
        }
        let tab = ThreadTab {
            thread,
            pinned: false,
            preview,
            used: 0,
        };
        let shown = self.list.iter().position(|tab| tab.preview && !tab.pinned);
        let at = match shown.filter(|_| preview) {
            Some(at) if replaceable(self.list[at].thread) => {
                self.list[at] = tab;
                at
            }
            kept => {
                if let Some(at) = kept {
                    self.list[at].preview = false;
                }
                let after = self.active.map_or(self.list.len(), |active| active + 1);
                let at = after.clamp(self.pinned_count(), self.list.len());
                self.list.insert(at, tab);
                at
            }
        };
        self.activate(at);
    }

    pub fn keep(&mut self, thread: ThreadId) {
        if let Some(at) = self.find(thread) {
            self.list[at].preview = false;
        }
    }

    fn keep_active(&mut self, active: Option<ThreadId>) {
        self.active = active.and_then(|thread| self.find(thread));
        if self.active.is_none() {
            let recent = self.list.iter().enumerate().max_by_key(|(_, tab)| tab.used);
            self.active = recent.map(|(at, _)| at);
        }
        self.reveal_active();
    }

    fn reveal_active(&self) {
        if let Some(at) = self.active {
            self.scroll.scroll_to_item(at);
        }
    }

    pub fn remove(&mut self, threads: &[ThreadId]) {
        let active = self.active().filter(|thread| !threads.contains(thread));
        self.list.retain(|tab| !threads.contains(&tab.thread));
        self.keep_active(active);
    }

    pub fn set_pinned(&mut self, thread: ThreadId, pinned: bool) {
        let Some(at) = self.find(thread) else {
            return;
        };
        if self.list[at].pinned == pinned {
            return;
        }
        let active = self.active();
        let mut tab = self.list.remove(at);
        tab.pinned = pinned;
        tab.preview = false;
        let to = self.pinned_count();
        self.list.insert(to, tab);
        self.keep_active(active);
    }

    pub fn others(&self, thread: ThreadId) -> Vec<ThreadId> {
        self.unpinned(|_, tab| tab.thread != thread)
    }

    pub fn right_of(&self, thread: ThreadId) -> Vec<ThreadId> {
        let from = self.find(thread);
        self.unpinned(|at, _| from.is_some_and(|from| at > from))
    }

    pub fn all(&self) -> Vec<ThreadId> {
        self.unpinned(|_, _| true)
    }

    fn unpinned(&self, picks: impl Fn(usize, &ThreadTab) -> bool) -> Vec<ThreadId> {
        self.list
            .iter()
            .enumerate()
            .filter(|(at, tab)| !tab.pinned && picks(*at, tab))
            .map(|(_, tab)| tab.thread)
            .collect()
    }

    fn by_use(&self) -> Vec<usize> {
        let mut order: Vec<usize> = (0..self.list.len()).collect();
        order.sort_by_key(|&at| Reverse(self.list[at].used));
        order
    }

    pub fn neighbour(&self, by_use: bool, forward: bool) -> Option<usize> {
        let len = self.list.len();
        let active = self.active.filter(|_| len > 1)?;
        match (by_use, forward) {
            (true, true) => self.by_use().get(1).copied(),
            (true, false) => self.by_use().last().copied(),
            (false, true) => Some((active + 1) % len),
            (false, false) => Some((active + len - 1) % len),
        }
    }

    pub fn can_move(&self, thread: ThreadId, by: isize) -> bool {
        let Some(at) = self.find(thread) else {
            return false;
        };
        let beside = at.checked_add_signed(by).and_then(|to| self.list.get(to));
        beside.is_some_and(|tab| tab.pinned == self.list[at].pinned)
    }

    pub fn move_tab(&mut self, from: usize, to: usize) -> bool {
        let Some(pinned) = self.list.get(from).map(|tab| tab.pinned) else {
            return false;
        };
        let split = self.pinned_count();
        let (first, last) = if pinned {
            (0, split - 1)
        } else {
            (split, self.list.len() - 1)
        };
        let to = to.clamp(first, last);
        if to == from {
            return false;
        }
        let active = self.active();
        let tab = self.list.remove(from);
        self.list.insert(to, tab);
        self.keep_active(active);
        true
    }
}
