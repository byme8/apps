use gpui::{Entity, ScrollHandle};

use super::changes::RowKey;
use super::compare::{FileDiffPane, Source};
use crate::git::status::Entry;

#[derive(Clone, Debug)]
pub struct StepFile {
    pub step: u64,
    pub time: String,
    pub path: String,
    pub old: Source,
    pub new: Source,
}

impl PartialEq for StepFile {
    fn eq(&self, other: &Self) -> bool {
        self.step == other.step && self.path == other.path
    }
}

impl Eq for StepFile {}

#[derive(Clone, PartialEq, Eq, Debug)]
pub enum TabKey {
    File(String),
    Diff(RowKey),
    Step(StepFile),
}

impl TabKey {
    pub fn path(&self) -> &str {
        match self {
            TabKey::File(path) => path,
            TabKey::Diff(key) => &key.path,
            TabKey::Step(file) => &file.path,
        }
    }
}

#[derive(Clone, PartialEq)]
pub enum Shown {
    File,
    Diff(RowKey, Entry),
    Step(StepFile),
}

pub struct EditorTab {
    pub key: TabKey,
    pub pinned: bool,
    pub preview: bool,
    pub pane: Option<Entity<FileDiffPane>>,
    pub shown: Option<Shown>,
    pub stale: bool,
    pub reveal: Option<(u32, usize)>,
    pub used: u64,
}

impl EditorTab {
    pub fn new(key: TabKey, preview: bool) -> Self {
        EditorTab {
            key,
            pinned: false,
            preview,
            pane: None,
            shown: None,
            stale: false,
            reveal: None,
            used: 0,
        }
    }
}

#[derive(Default)]
pub struct Tabs {
    pub list: Vec<EditorTab>,
    pub active: Option<usize>,
    pub scroll: ScrollHandle,
    pub back: Vec<TabKey>,
    pub nav: super::nav_history::NavHistory,
    pub restored: bool,
    pub focus_left: bool,
    pub mode_chosen: bool,
    clock: u64,
}

impl Tabs {
    pub fn find(&self, key: &TabKey) -> Option<usize> {
        self.list.iter().position(|t| t.key == *key)
    }

    pub fn active_tab(&self) -> Option<&EditorTab> {
        self.active.and_then(|i| self.list.get(i))
    }

    pub fn active_key(&self) -> Option<TabKey> {
        self.active_tab().map(|t| t.key.clone())
    }

    pub fn pinned_count(&self) -> usize {
        self.list.iter().filter(|t| t.pinned).count()
    }

    pub fn activate(&mut self, i: usize) {
        if let Some(tab) = self.list.get_mut(i) {
            self.clock += 1;
            tab.used = self.clock;
            self.active = Some(i);
            self.scroll.scroll_to_item(i);
        }
    }

    pub fn open(&mut self, tab: EditorTab, replaceable: impl Fn(&EditorTab) -> bool) -> usize {
        if let Some(i) = self.find(&tab.key) {
            if !tab.preview {
                self.list[i].preview = false;
            }
            self.activate(i);
            return i;
        }
        let preview_at = self
            .list
            .iter()
            .position(|t| t.preview && !t.pinned)
            .filter(|_| tab.preview);
        let i = match preview_at {
            Some(i) if replaceable(&self.list[i]) => {
                self.list[i] = tab;
                i
            }
            other => {
                if let Some(i) = other {
                    self.list[i].preview = false;
                }
                let after = self.active.map_or(self.list.len(), |a| a + 1);
                let at = after.clamp(self.pinned_count(), self.list.len());
                self.list.insert(at, tab);
                at
            }
        };
        self.activate(i);
        i
    }

    fn keep_active(&mut self, active: Option<TabKey>) {
        self.active = active.and_then(|k| self.find(&k));
        if self.active.is_none() {
            let recent = self.list.iter().enumerate().max_by_key(|(_, t)| t.used);
            self.active = recent.map(|(i, _)| i);
        }
        if let Some(i) = self.active {
            self.scroll.scroll_to_item(i);
        }
    }

    pub fn remove(&mut self, keys: &[TabKey]) {
        let active = self.active_key().filter(|k| !keys.contains(k));
        self.list.retain(|t| !keys.contains(&t.key));
        self.keep_active(active);
    }

    pub fn set_pinned(&mut self, i: usize, pinned: bool) {
        if i >= self.list.len() || self.list[i].pinned == pinned {
            return;
        }
        let active = self.active_key();
        let mut tab = self.list.remove(i);
        tab.pinned = pinned;
        tab.preview = false;
        let at = self.pinned_count();
        self.list.insert(at, tab);
        self.keep_active(active);
    }

    pub fn others(&self, i: usize) -> Vec<TabKey> {
        let keep = self.list.get(i).map(|t| t.key.clone());
        self.unpinned(|_, t| Some(&t.key) != keep.as_ref())
    }

    pub fn right_of(&self, i: usize) -> Vec<TabKey> {
        self.unpinned(|at, _| at > i)
    }

    pub fn all(&self) -> Vec<TabKey> {
        self.unpinned(|_, _| true)
    }

    fn unpinned(&self, pick: impl Fn(usize, &EditorTab) -> bool) -> Vec<TabKey> {
        self.list
            .iter()
            .enumerate()
            .filter(|(i, t)| !t.pinned && pick(*i, t))
            .map(|(_, t)| t.key.clone())
            .collect()
    }

    pub fn by_use(&self) -> Vec<usize> {
        let mut order: Vec<usize> = (0..self.list.len()).collect();
        order.sort_by_key(|&i| std::cmp::Reverse(self.list[i].used));
        order
    }

    pub fn move_tab(&mut self, from: usize, to: usize) -> bool {
        let len = self.list.len();
        let Some(pinned) = self.list.get(from).map(|t| t.pinned) else {
            return false;
        };
        let split = self.pinned_count();
        let (lo, hi) = if pinned {
            (0, split - 1)
        } else {
            (split, len - 1)
        };
        let to = to.clamp(lo, hi);
        if to == from {
            return false;
        }
        let active = self.active_key();
        let tab = self.list.remove(from);
        self.list.insert(to, tab);
        self.keep_active(active);
        true
    }

    pub fn rekey(&mut self, i: usize, key: TabKey, dirty: impl Fn(&EditorTab) -> bool) {
        if let Some(other) = self.find(&key).filter(|o| *o != i) {
            let (keep, drop) = match (dirty(&self.list[i]), dirty(&self.list[other])) {
                (false, _) => (other, i),
                (true, false) => (i, other),
                (true, true) => return,
            };
            let gone = self.list[drop].key.clone();
            let active = self
                .active_key()
                .map(|k| if k == gone { key.clone() } else { k });
            self.list[keep].pinned |= self.list[drop].pinned;
            self.list[keep].key = key;
            if keep == i {
                self.list[i].shown = None;
            }
            self.list.remove(drop);
            self.keep_active(active);
            return;
        }
        let tab = &mut self.list[i];
        tab.key = key;
        tab.shown = None;
    }
}

#[cfg(test)]
#[path = "tabs_tests.rs"]
mod tests;
