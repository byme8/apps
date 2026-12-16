use std::collections::{BTreeMap, HashSet};
use std::io;
use std::path::{Path, PathBuf};
use std::sync::Mutex;
use std::sync::atomic::{AtomicU64, Ordering};

use gpui::{AppContext, Context};

use super::shell::Shell;
use super::wrap_pref::{self, WrapPrefs};
use crate::recent::{self, Recent};
use crate::state_file::Loaded;
use crate::tree_state;

static SAVE_SEQ: AtomicU64 = AtomicU64::new(0);
static WRITTEN: Mutex<BTreeMap<PathBuf, u64>> = Mutex::new(BTreeMap::new());

fn save_tree(
    dir: &Path,
    root: PathBuf,
    seq: u64,
    keys: &HashSet<String>,
) -> io::Result<Option<String>> {
    let mut written = WRITTEN.lock().unwrap_or_else(|e| e.into_inner());
    if written.get(&root).is_some_and(|w| *w > seq) {
        return Ok(None);
    }
    let saved = tree_state::save(dir, &root, keys);
    written.insert(root, seq);
    saved
}

impl Shell {
    pub fn repo_name(&self) -> Option<String> {
        let Some(repo) = self.repo.as_ref() else {
            return self.workspace_name();
        };
        let name = repo.file_name().map_or_else(
            || repo.display().to_string(),
            |n| n.to_string_lossy().into_owned(),
        );
        Some(match (self.workspace_name(), &self.workspace) {
            (Some(ws), Some(w)) if !recent::same(&w.root, repo) => format!("{ws} / {name}"),
            _ => name,
        })
    }

    pub fn set_state_dir(&mut self, dir: Option<PathBuf>, cx: &mut Context<Self>) {
        self.state_dir = dir.clone();
        wrap_pref::init(dir.clone(), cx);
        cx.observe_global::<WrapPrefs>(|shell, cx| {
            if cx.global::<WrapPrefs>().note.is_some()
                && let Some(note) = cx.global_mut::<WrapPrefs>().note.take()
            {
                shell.ops.note = Some((note, true));
                cx.notify();
            }
        })
        .detach();
        let Some(dir) = dir else {
            return;
        };
        let task = cx.background_spawn(async move { recent::load(&dir) });
        cx.spawn(async move |this, cx| {
            let loaded = task.await;
            let _ = this.update(cx, |shell, cx| {
                if shell.recent.is_empty() {
                    shell.apply_recent(loaded, "Recent list not read");
                }
                cx.notify();
            });
        })
        .detach();
    }

    fn apply_recent(&mut self, loaded: io::Result<Loaded<Vec<Recent>>>, failed: &str) {
        match loaded {
            Ok(Loaded { value, note }) => {
                self.recent = value;
                self.start.identities.clear();
                if let Some(note) = note {
                    self.ops.note = Some((note, true));
                }
            }
            Err(e) => self.ops.note = Some((format!("{failed}: {e}"), true)),
        }
        self.start_sel = self.start_sel.min(self.recent.len().saturating_sub(1));
    }

    pub fn save_collapsed(&mut self, cx: &mut Context<Self>) {
        let (Some(dir), Some(root)) = (self.state_dir.clone(), self.repo.clone()) else {
            return;
        };
        let keys = self.collapsed.clone();
        let seq = SAVE_SEQ.fetch_add(1, Ordering::Relaxed) + 1;
        let task = cx.background_spawn(async move { save_tree(&dir, root, seq, &keys) });
        cx.spawn(async move |this, cx| {
            let saved = task.await;
            let _ = this.update(cx, |shell, cx| {
                match saved {
                    Ok(None) => return,
                    Ok(Some(note)) => shell.ops.note = Some((note, true)),
                    Err(e) => shell.ops.note = Some((format!("Tree state not saved: {e}"), true)),
                }
                cx.notify();
            });
        })
        .detach();
    }

    pub(super) fn remember(
        &mut self,
        root: PathBuf,
        active: Option<PathBuf>,
        cx: &mut Context<Self>,
    ) {
        let Some(dir) = self.state_dir.clone() else {
            return;
        };
        let task = cx.background_spawn(async move {
            recent::record_active(&dir, &root, recent::now(), active.as_deref())
        });
        cx.spawn(async move |this, cx| {
            let recorded = task.await;
            let _ = this.update(cx, |shell, cx| {
                shell.apply_recent(recorded, "Recent list not saved");
                cx.notify();
            });
        })
        .detach();
    }

    pub fn forget(&mut self, path: &Path, cx: &mut Context<Self>) {
        let Some(dir) = self.state_dir.clone() else {
            return;
        };
        let path = path.to_path_buf();
        let task = cx.background_spawn(async move { recent::remove(&dir, &path) });
        cx.spawn(async move |this, cx| {
            let removed = task.await;
            let _ = this.update(cx, |shell, cx| {
                shell.apply_recent(removed, "Recent list not saved");
                cx.notify();
            });
        })
        .detach();
    }
}
