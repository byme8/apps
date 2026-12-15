use std::collections::BTreeMap;
use std::io;
use std::path::{Path, PathBuf};
use std::sync::Mutex;
use std::sync::atomic::{AtomicU64, Ordering};

use gpui::{AppContext, Context};

use super::changes::{LeftMode, RowKey};
use super::changes_diff::{group_name, group_named};
use super::shell::Shell;
use super::tabs::{EditorTab, TabKey, Tabs};
use crate::state_file::Loaded;
use crate::tabs_state::{self, SavedKind, SavedTab, SavedTabs};

type Restored = (Option<String>, (Option<String>, Tabs));

static SAVE_SEQ: AtomicU64 = AtomicU64::new(0);
static WRITTEN: Mutex<BTreeMap<PathBuf, u64>> = Mutex::new(BTreeMap::new());

impl Tabs {
    pub fn merge_restored(&mut self, restored: Tabs) {
        let active = self.active_key().or_else(|| restored.active_key());
        let mut list = restored.list;
        for tab in std::mem::take(&mut self.list) {
            match list.iter().position(|t| t.key == tab.key) {
                Some(at) => {
                    let into = &mut list[at];
                    into.preview &= tab.preview;
                    into.pane = tab.pane;
                    into.shown = tab.shown;
                    into.reveal = tab.reveal;
                    into.used = tab.used;
                }
                None if tab.pinned => {
                    let at = list.iter().filter(|t| t.pinned).count();
                    list.insert(at, tab);
                }
                None => list.push(tab),
            }
        }
        self.list = list;
        let at = active.and_then(|k| self.find(&k));
        self.active = None;
        if let Some(i) = at {
            self.activate(i);
        }
    }
}

fn save_in_order(
    dir: &Path,
    root: PathBuf,
    seq: u64,
    tabs: &SavedTabs,
) -> io::Result<Option<String>> {
    let mut written = WRITTEN.lock().unwrap_or_else(|e| e.into_inner());
    if written.get(&root).is_some_and(|w| *w > seq) {
        return Ok(None);
    }
    let saved = tabs_state::save(dir, &root, tabs);
    written.insert(root, seq);
    saved
}

fn mode_name(mode: LeftMode) -> Option<String> {
    match mode {
        LeftMode::Repos => None,
        LeftMode::Branches => Some("branches".into()),
        LeftMode::History => Some("history".into()),
        LeftMode::Changes => Some("changes".into()),
        LeftMode::Files => Some("files".into()),
    }
}

fn saved_key(key: &TabKey) -> Option<SavedKind> {
    match key {
        TabKey::File(path) => Some(SavedKind::File { path: path.clone() }),
        TabKey::Diff(k) => Some(SavedKind::Diff {
            group: group_name(k.group).into(),
            path: k.path.clone(),
        }),
        TabKey::Step(_) => None,
    }
}

fn to_save(mode: LeftMode, tabs: &Tabs) -> SavedTabs {
    let kept: Vec<(u64, SavedTab)> = tabs
        .list
        .iter()
        .enumerate()
        .filter_map(|(i, t)| {
            let tab = SavedTab {
                kind: saved_key(&t.key)?,
                pinned: t.pinned,
                preview: t.preview,
            };
            let active = tabs.active == Some(i);
            Some((if active { u64::MAX } else { t.used }, tab))
        })
        .collect();
    let recent = kept.iter().enumerate().max_by_key(|(_, (used, _))| *used);
    SavedTabs {
        mode: mode_name(mode),
        active: recent.map(|(i, _)| i).filter(|_| tabs.active.is_some()),
        tabs: kept.into_iter().map(|(_, tab)| tab).collect(),
    }
}

fn tab_key(kind: SavedKind) -> Option<TabKey> {
    Some(match kind {
        SavedKind::File { path } => TabKey::File(path),
        SavedKind::Diff { group, path } => TabKey::Diff(RowKey {
            group: group_named(&group)?,
            path,
        }),
    })
}

fn existing(root: &Path, saved: SavedTabs) -> SavedTabs {
    let active = saved.active;
    let mut kept = SavedTabs {
        mode: saved.mode,
        ..SavedTabs::default()
    };
    for (i, tab) in saved.tabs.into_iter().enumerate() {
        if let SavedKind::File { path } = &tab.kind
            && !root.join(path).is_file()
        {
            continue;
        }
        if Some(i) == active {
            kept.active = Some(kept.tabs.len());
        }
        kept.tabs.push(tab);
    }
    kept
}

fn restored_tabs(saved: SavedTabs) -> (Option<String>, Tabs) {
    let mut tabs = Tabs::default();
    let active = saved.active;
    for (i, s) in saved.tabs.into_iter().enumerate() {
        let Some(key) = tab_key(s.kind) else {
            continue;
        };
        let mut tab = EditorTab::new(key, s.preview);
        tab.pinned = s.pinned;
        tab.used = if Some(i) == active { 2 } else { 1 };
        if tab.pinned {
            let at = tabs.pinned_count();
            tabs.list.insert(at, tab);
        } else {
            tabs.list.push(tab);
        }
    }
    let at = tabs.list.iter().position(|t| t.used == 2);
    tabs.active = at.or((!tabs.list.is_empty()).then_some(0));
    (saved.mode, tabs)
}

impl Shell {
    pub fn persist_tabs(&mut self, cx: &mut Context<Self>) {
        if !self.changes.tabs.restored {
            return;
        }
        let (Some(dir), Some(root)) = (self.state_dir.clone(), self.repo.clone()) else {
            return;
        };
        let saved = to_save(self.changes.mode, &self.changes.tabs);
        let seq = SAVE_SEQ.fetch_add(1, Ordering::Relaxed) + 1;
        let task = cx.background_spawn(async move { save_in_order(&dir, root, seq, &saved) });
        cx.spawn(async move |this, cx| {
            let saved = task.await;
            let _ = this.update(cx, |shell, cx| {
                match saved {
                    Ok(None) => return,
                    Ok(Some(note)) => shell.ops.note = Some((note, true)),
                    Err(e) => shell.ops.note = Some((format!("Tabs not saved: {e}"), true)),
                }
                cx.notify();
            });
        })
        .detach();
    }

    pub(super) fn load_tabs(&mut self, cx: &mut Context<Self>) {
        let (Some(dir), Some(root)) = (self.state_dir.clone(), self.repo.clone()) else {
            self.changes.tabs.restored = true;
            return;
        };
        let generation = self.open_gen;
        let task = cx.background_spawn(async move {
            let loaded = tabs_state::load(&dir, &root);
            loaded.map(|Loaded { value, note }| (note, existing(&root, value)))
        });
        cx.spawn(async move |this, cx| {
            let loaded = task.await.map(|(note, saved)| (note, restored_tabs(saved)));
            let _ = this.update(cx, |shell, cx| {
                if shell.open_gen != generation {
                    return;
                }
                shell.apply_saved_tabs(loaded, cx);
            });
        })
        .detach();
    }

    fn apply_saved_tabs(&mut self, loaded: io::Result<Restored>, cx: &mut Context<Self>) {
        let (mode, tabs) = match loaded {
            Ok((note, restored)) => {
                if let Some(note) = note {
                    self.ops.note = Some((note, true));
                }
                restored
            }
            Err(e) => {
                self.ops.note = Some((format!("Tabs not read: {e}"), true));
                (None, Tabs::default())
            }
        };
        self.changes.tabs.merge_restored(tabs);
        let mode = match mode.as_deref() {
            Some("history") => Some(LeftMode::History),
            Some("changes") => Some(LeftMode::Changes),
            Some("files") => Some(LeftMode::Files),
            _ => None,
        };
        let untouched = self.changes.mode == LeftMode::Branches
            && self.launch.mode.is_none()
            && !self.changes.tabs.mode_chosen;
        if let (Some(mode), true) = (mode, untouched) {
            self.changes.mode = mode;
            self.changes.tabs.focus_left = true;
            if mode == LeftMode::Files {
                self.ensure_files(cx);
            }
        }
        self.changes.tabs.restored = true;
        if self.changes.loaded {
            self.follow_entries(cx);
            self.open_first_change(cx);
        }
        self.sync_left_to_tab(cx);
        cx.notify();
    }
}
