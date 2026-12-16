use std::collections::VecDeque;
use std::hash::{DefaultHasher, Hash, Hasher};
use std::time::Instant;

use gpui::Context;

use super::diff_load::{Loaded, Source};
use super::diff_pane::{FileDiffPane, PaneState};
use super::diff_save::Disk;
use crate::git::content::FileContent;

const BUDGET_BYTES: usize = 64 * 1024 * 1024;

pub fn stamp(value: &impl Hash) -> u64 {
    let mut h = DefaultHasher::new();
    value.hash(&mut h);
    h.finish()
}

pub fn measure(
    old: &Option<FileContent>,
    new: &Option<FileContent>,
    disk: Option<Disk>,
) -> (u64, usize) {
    let old = old.as_ref().map(|c| &c.bytes);
    let new = new.as_ref().map(|c| &c.bytes);
    let bytes = old.map_or(0, |b| b.len()) + new.map_or(0, |b| b.len());
    (stamp(&(old, new, disk)), bytes)
}

impl FileDiffPane {
    pub(super) fn text_shown(&self) -> bool {
        match self.state {
            PaneState::Ready => !self.showing_image() && !self.showing_markdown(),
            PaneState::Loading { held, .. } => held,
            PaneState::Idle | PaneState::Note(_) => false,
        }
    }

    pub(super) fn show_cached(&mut self, key: &Key, text_shown: bool, cx: &mut Context<Self>) {
        let cached = self.cache.get(key);
        if self.same_file {
            match cached {
                Some(f) if self.shown_stamp != Some(f.stamp) => {
                    self.shown_stamp = Some(f.stamp);
                    self.apply(f.loaded, cx);
                }
                _ => self.lsp_loaded(cx),
            }
            return;
        }
        self.shown_stamp = cached.as_ref().map(|f| f.stamp);
        match cached {
            Some(fetched) => self.apply(fetched.loaded, cx),
            None => {
                self.view.update(cx, |v, cx| v.set_editable(false, cx));
                self.disk = None;
                let since = match self.state {
                    PaneState::Loading { since, .. } => since,
                    _ => Instant::now(),
                };
                self.state = PaneState::Loading {
                    since,
                    held: text_shown,
                };
            }
        }
    }

    pub(super) fn revalidate(
        &mut self,
        generation: u64,
        key: Key,
        fetched: Fetched,
        cx: &mut Context<Self>,
    ) {
        self.cache.put(key, fetched.clone());
        let fresh = self.shown_stamp == Some(fetched.stamp);
        if generation != self.generation || fresh || self.view.read(cx).is_dirty() {
            return;
        }
        self.shown_stamp = Some(fetched.stamp);
        self.apply(fetched.loaded, cx);
    }
}

#[derive(Clone)]
pub struct Fetched {
    pub loaded: Loaded,
    pub stamp: u64,
    pub bytes: usize,
}

impl Fetched {
    pub fn note(note: String) -> Self {
        Self {
            stamp: stamp(&note),
            loaded: Loaded::Note(note),
            bytes: 0,
        }
    }
}

#[derive(Clone, PartialEq, Eq)]
pub struct Key {
    old: Source,
    new: Source,
    path: String,
}

impl Key {
    pub fn new(old: &Source, new: &Source, path: &str) -> Self {
        Self {
            old: old.clone(),
            new: new.clone(),
            path: path.to_string(),
        }
    }
}

#[derive(Default)]
pub struct DiffCache {
    entries: VecDeque<(Key, Fetched)>,
}

impl DiffCache {
    pub fn get(&mut self, key: &Key) -> Option<Fetched> {
        let at = self.entries.iter().position(|(k, _)| k == key)?;
        let entry = self.entries.remove(at)?;
        let hit = entry.1.clone();
        self.entries.push_front(entry);
        Some(hit)
    }

    pub fn put(&mut self, key: Key, fetched: Fetched) {
        self.entries.retain(|(k, _)| *k != key);
        self.entries.push_front((key, fetched));
        let mut total = 0;
        let keep = self
            .entries
            .iter()
            .take_while(|(_, f)| {
                total += f.bytes;
                total <= BUDGET_BYTES
            })
            .count();
        self.entries.truncate(keep);
    }

    pub fn clear(&mut self) {
        self.entries.clear();
    }
}
