use std::collections::{HashMap, HashSet};
use std::path::PathBuf;

use gpui::{AppContext, Context, Entity, FocusHandle, ListAlignment, ListState, Window, px};

use super::changes::LeftMode;
use super::compare::FileDiffPane;
use super::shell::{LIST_OVERDRAW, Shell};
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
    pub view: Option<Entity<FileDiffPane>>,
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
            view: None,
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
        self.rows.clear();
        self.push_rows("", 0);
        let top = self.list.logical_scroll_top();
        self.list.reset(self.rows.len());
        self.list.scroll_to(top);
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
    pub fn ensure_files(&mut self, window: &mut Window, cx: &mut Context<Self>) {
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
            let view = cx.new(|cx| FileDiffPane::new(repo, window, cx));
            self.files.view = Some(self.follow_navigation(view, LeftMode::Files, cx));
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
        let task =
            cx.background_spawn(async move { files::list_dir(&scanned, &rel, parent_ignored) });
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
        if let Some(view) = self.files.view.clone() {
            view.update(cx, |v, cx| v.reload(cx));
        }
    }

    pub fn select_file_row(&mut self, rel: String, cx: &mut Context<Self>) {
        self.files.sel = Some(rel.clone());
        self.files.reveal = None;
        if let Some(i) = self.files.row_of(&rel) {
            self.files.list.scroll_to_reveal_item(i);
            let is_dir = self.files.rows[i].entry.is_dir;
            if let (false, Some(view)) = (is_dir, self.files.view.clone()) {
                view.update(cx, |v, cx| v.show_file(rel, cx));
            }
        }
        cx.notify();
    }
}
