use std::collections::{HashMap, HashSet};
use std::path::PathBuf;

use gpui::{AppContext, Context, FocusHandle, ListAlignment, ListState, px};

use super::scroll_keep::ScrollKeep;
use super::shell::{LIST_OVERDRAW, Shell};
use super::tabs::TabKey;
use crate::git::file_changes::Change;
use crate::git::files::{self, FileEntry};

pub struct FileRow {
    pub entry: FileEntry,
    pub depth: usize,
}

pub struct Files {
    pub root: Option<PathBuf>,
    pub dirs: HashMap<String, Vec<FileEntry>>,
    pub open: HashSet<String>,
    pub rows: Vec<FileRow>,
    pub sel: Option<String>,
    pub list: ListState,
    pub focus: FocusHandle,
    pub changes: HashMap<String, Change>,
    pub reveal: Option<String>,
    generation: u64,
}

impl Files {
    pub fn new(cx: &mut Context<Shell>) -> Self {
        Files {
            root: None,
            dirs: HashMap::new(),
            open: HashSet::new(),
            rows: Vec::new(),
            sel: None,
            list: ListState::new(0, ListAlignment::Top, px(LIST_OVERDRAW)),
            focus: cx.focus_handle().tab_stop(true),
            changes: HashMap::new(),
            reveal: None,
            generation: 0,
        }
    }

    fn push_rows(&mut self, dir: &str, depth: usize) {
        let Some(entries) = self.dirs.get(dir).cloned() else {
            return;
        };
        for entry in entries {
            let open = entry.is_dir && self.open.contains(&entry.rel);
            let rel = entry.rel.clone();
            self.rows.push(FileRow { entry, depth });
            if open {
                self.push_rows(&rel, depth + 1);
            }
        }
    }

    pub fn rebuild(&mut self) {
        let keep = ScrollKeep::of(&self.list, |i| {
            self.rows.get(i).map(|r| r.entry.rel.clone())
        });
        self.rows.clear();
        self.push_rows("", 0);
        keep.restore(&self.list, self.rows.iter().map(|r| r.entry.rel.clone()));
    }

    pub fn row_of(&self, rel: &str) -> Option<usize> {
        self.rows.iter().position(|r| r.entry.rel == rel)
    }

    pub fn reveal_pending(&mut self) {
        let Some(target) = self.reveal.as_deref() else {
            return;
        };
        if let Some(i) = self.row_of(target) {
            self.list.scroll_to_reveal_item(i);
            self.reveal = None;
            return;
        }
        let parent = target.rsplit_once('/').map_or("", |(dir, _)| dir);
        if self.dirs.contains_key(parent) {
            self.reveal = None;
        }
    }

    pub fn selected(&self) -> Option<&FileRow> {
        self.sel
            .as_deref()
            .and_then(|s| self.row_of(s))
            .map(|i| &self.rows[i])
    }
}

impl Shell {
    pub fn ensure_files(&mut self, cx: &mut Context<Self>) {
        let Some(repo) = self.repo.clone() else {
            return;
        };
        if self.files.root.as_ref() != Some(&repo) {
            let f = &mut self.files;
            f.root = Some(repo.clone());
            f.dirs.clear();
            f.open.clear();
            f.sel = None;
            f.reveal = None;
            f.generation += 1;
            f.rebuild();
            self.load_dir(String::new(), false, cx);
        }
    }

    pub(super) fn load_dir(&mut self, dir: String, parent_ignored: bool, cx: &mut Context<Self>) {
        let Some(root) = self.files.root.clone() else {
            return;
        };
        let generation = self.files.generation;
        let scanned = root.clone();
        let rel = dir.clone();
        let git_ignores = !self.plain_folder();
        let task = cx.background_spawn(async move {
            files::list_dir(&scanned, &rel, parent_ignored, git_ignores)
        });
        cx.spawn(async move |this, cx| {
            let entries = task.await;
            let _ = this.update(cx, |shell, cx| {
                let f = &mut shell.files;
                if f.generation == generation && f.root.as_ref() == Some(&root) {
                    f.dirs.insert(dir, entries);
                    f.rebuild();
                    f.reveal_pending();
                    cx.notify();
                }
            });
        })
        .detach();
    }

    pub fn set_dir_open(&mut self, rel: &str, open: bool, cx: &mut Context<Self>) {
        let Some(i) = self.files.row_of(rel) else {
            return;
        };
        let entry = self.files.rows[i].entry.clone();
        if !entry.is_dir || self.files.open.contains(rel) == open {
            return;
        }
        if open {
            self.files.open.insert(entry.rel.clone());
            if !self.files.dirs.contains_key(&entry.rel) {
                self.load_dir(entry.rel.clone(), entry.ignored, cx);
            }
        } else {
            self.files.open.remove(rel);
        }
        self.files.rebuild();
        cx.notify();
    }

    pub fn reload_files(&mut self, cx: &mut Context<Self>) {
        let dirs: Vec<(String, bool)> = self
            .files
            .dirs
            .keys()
            .map(|dir| {
                let ignored = self
                    .files
                    .dirs
                    .values()
                    .flatten()
                    .any(|e| &e.rel == dir && e.ignored);
                (dir.clone(), ignored)
            })
            .collect();
        for (dir, ignored) in dirs {
            self.load_dir(dir, ignored, cx);
        }
        self.reload_tabs(cx);
    }

    pub fn select_file_row(&mut self, rel: String, cx: &mut Context<Self>) {
        self.files.sel = Some(rel.clone());
        self.files.reveal = None;
        if let Some(i) = self.files.row_of(&rel) {
            self.files.list.scroll_to_reveal_item(i);
            if !self.files.rows[i].entry.is_dir {
                self.open_tab(TabKey::File(rel), true, cx);
            }
        }
        cx.notify();
    }
}
