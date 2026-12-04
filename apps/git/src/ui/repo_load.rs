use std::collections::HashSet;
use std::io;
use std::path::{Path, PathBuf};

use gpui::{AppContext, Context};

use super::branches::{ALL_KEY, BranchTree};
use super::changes::LeftMode;
use super::details::Details;
use super::flow::FlowState;
use super::log_model::LogModel;
use super::shell::{Pane, Shell, View};
use super::workspace::{Found, find};
use crate::git::log::LogScope;
use crate::git::refs::{self, Refs};
use crate::git::repo::{self, Head};
use crate::git::status::{self, Entry, WorkStatus};
use crate::state_file::Loaded;
use crate::tree_state;

struct Meta {
    head: Head,
    refs: Refs,
    work: WorkStatus,
    entries: Vec<Entry>,
    flow: FlowState,
    tree: Option<io::Result<Loaded<HashSet<String>>>>,
}

fn read_meta(root: &Path, tree_dir: Option<PathBuf>) -> Meta {
    let refs = refs::list(root).unwrap_or_default();
    let entries = status::entries(root).unwrap_or_default();
    Meta {
        tree: tree_dir.map(|dir| tree_state::load(&dir, root)),
        head: repo::head(root).unwrap_or_default(),
        flow: FlowState::read(root, &refs),
        refs,
        work: status::counts(&entries),
        entries,
    }
}

pub fn scope_for(key: &str) -> LogScope {
    if key == ALL_KEY {
        LogScope::All
    } else {
        LogScope::Revs(vec![key.to_string()])
    }
}

impl Shell {
    fn refuse_while_busy(&mut self, cx: &mut Context<Self>) -> bool {
        if !self.busy() {
            return false;
        }
        self.ops.note = Some((
            "Wait for the running operation to finish before opening another repository.".into(),
            true,
        ));
        cx.notify();
        true
    }

    pub fn open_path(&mut self, path: PathBuf, explicit: bool, cx: &mut Context<Self>) {
        if self.refuse_while_busy(cx) {
            return;
        }
        self.opening = true;
        self.open_gen += 1;
        let generation = self.open_gen;
        let shown = path.display().to_string();
        let state_dir = self.state_dir.clone();
        let found = cx.background_spawn(async move { find(path, state_dir, explicit) });
        cx.spawn(async move |this, cx| {
            let found = found.await;
            let _ = this.update(cx, |shell, cx| {
                if shell.open_gen != generation {
                    return;
                }
                shell.opening = false;
                match found {
                    Found::Workspace(root, repos, active) => {
                        shell.set_workspace(root, repos, active, cx)
                    }
                    Found::Repo(root) => {
                        shell.workspace = None;
                        shell.open_repo(root, cx)
                    }
                    Found::Nothing if explicit => {
                        shell.repo_error = Some(
                            format!("{shown} is not inside a Git repository and holds none.")
                                .into(),
                        );
                    }
                    Found::Nothing => {}
                }
                cx.notify();
            });
        })
        .detach();
        cx.notify();
    }

    pub fn open_repo(&mut self, root: PathBuf, cx: &mut Context<Self>) {
        if self.refuse_while_busy(cx) {
            return;
        }
        self.reset_repo(cx);
        self.open_gen += 1;
        self.opening = false;
        match self.workspace.as_ref().filter(|w| w.find(&root).is_some()) {
            Some(ws) => self.remember(ws.root.clone(), Some(root.clone()), cx),
            None => {
                self.workspace = None;
                self.remember(root.clone(), None, cx);
            }
        }
        self.tree_pending = self.state_dir.is_some();
        self.repo = Some(root);
        self.refresh_branch_rows(cx);
        self.load_log(LogScope::All, cx);
        self.load_meta(cx);
    }

    pub fn close_repo(&mut self, cx: &mut Context<Self>) {
        if self.busy() {
            return;
        }
        self.reset_repo(cx);
        self.open_gen += 1;
        self.opening = false;
        self.repo = None;
        self.workspace = None;
        if self.changes.mode == LeftMode::Repos {
            self.changes.mode = LeftMode::Branches;
        }
        self.refresh_branch_rows(cx);
        self.start_sel = 0;
        cx.notify();
    }

    fn reset_repo(&mut self, cx: &mut Context<Self>) {
        self.log_handle = None;
        self.log_gen += 1;
        self.meta_gen += 1;
        self.meta_loading = false;
        self.log = LogModel::new(None, "");
        self.log_list.reset(0);
        for field in [self.log_filter.clone(), self.branch_filter.clone()] {
            if !field.read(cx).text().is_empty() {
                field.update(cx, |f, cx| f.set_text("", cx));
            }
        }
        self.details = Details::None;
        self.file_sel = None;
        self.files_list.reset(0);
        self.chrome.log_glide = Default::default();
        self.chrome.files_glide = Default::default();
        self.head = Head::default();
        self.tree = BranchTree::new(&Refs::default(), &[]);
        self.flow = FlowState::default();
        self.refs = Refs::default();
        self.work = WorkStatus::default();
        self.collapsed.clear();
        self.tree_pending = false;
        self.repo_error = None;
        self.diff = None;
        self.reset_changes();
        self.compare = None;
        self.compare_refs = None;
        self.view = View::Log;
        self.pane = Pane::Log;
        self.scope_key = ALL_KEY.into();
        self.branch_sel.clear();
        self.branch_sel.set_focus(ALL_KEY.into());
        self.menu = None;
        self.switcher = None;
        self.ops.dialog = None;
        self.chrome.picker = None;
        self.ops.note = None;
    }

    pub fn refresh(&mut self, cx: &mut Context<Self>) {
        self.rescan_workspace(cx);
        if self.repo.is_none() {
            return;
        }
        self.changes.reload = true;
        self.load_log(scope_for(&self.scope_key), cx);
        self.load_meta(cx);
        if let (Some(compare), Some(_)) = (self.compare.clone(), &self.compare_refs) {
            compare.update(cx, |view, cx| view.refresh(cx));
        }
    }

    pub fn load_meta(&mut self, cx: &mut Context<Self>) {
        self.load_workspace_status(cx);
        let Some(root) = self.repo.clone() else {
            return;
        };
        self.meta_gen += 1;
        self.meta_loading = true;
        let generation = self.meta_gen;
        let tree_dir = self.state_dir.clone().filter(|_| self.tree_pending);
        let task = cx.background_spawn(async move { read_meta(&root, tree_dir) });
        cx.spawn(async move |this, cx| {
            let meta = task.await;
            let _ = this.update(cx, |shell, cx| {
                if shell.meta_gen == generation {
                    shell.apply_meta(meta, cx);
                }
            });
        })
        .detach();
    }

    fn apply_meta(&mut self, meta: Meta, cx: &mut Context<Self>) {
        self.meta_loading = false;
        self.head = meta.head;
        self.log.set_head(self.head.hash.clone());
        let r = &meta.refs;
        let scope_gone = self.scope_key != ALL_KEY
            && !r
                .locals
                .iter()
                .chain(&r.remotes)
                .chain(&r.tags)
                .any(|x| x.full == self.scope_key);
        if let Some(tree) = meta.tree {
            self.tree_pending = false;
            match tree {
                Ok(Loaded { value, note }) => {
                    self.collapsed = value;
                    if let Some(note) = note {
                        self.ops.note = Some((note, true));
                    }
                }
                Err(e) => self.ops.note = Some((format!("Tree state not read: {e}"), true)),
            }
        }
        self.flow = meta.flow;
        self.tree = BranchTree::new(r, &self.flow.order());
        self.work = meta.work;
        self.apply_entries(meta.entries, cx);
        self.refs = meta.refs.clone();
        self.refresh_branch_rows(cx);
        self.scope_to_head(cx);
        if scope_gone {
            self.scope_key = ALL_KEY.into();
            self.branch_sel.set_focus(ALL_KEY.into());
            self.load_log(LogScope::All, cx);
        }
        cx.notify();
    }
}
