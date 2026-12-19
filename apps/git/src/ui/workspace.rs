use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};

use gpui::{AppContext, Context, ListAlignment, ListState, px};

use super::changes::LeftMode;
use super::folder::Folder;
use super::shell::{LIST_OVERDRAW, Pane, Shell, View};
use crate::git::log::LogScope;
use crate::git::workspace::{self, FoundRepo};
use crate::git::workspace_status::RepoStatus;
use crate::recent;

pub struct Workspace {
    pub root: PathBuf,
    pub repos: Vec<FoundRepo>,
    pub collapsed: HashSet<PathBuf>,
    pub rows: Vec<usize>,
    pub focus: Option<PathBuf>,
    pub list: ListState,
    pub scope_head: bool,
    pub status: HashMap<PathBuf, RepoStatus>,
    pub status_gen: u64,
    pub scan_gen: u64,
    pub folder: Folder,
}

impl Workspace {
    pub fn new(root: PathBuf, repos: Vec<FoundRepo>) -> Self {
        let mut ws = Workspace {
            root,
            repos,
            collapsed: HashSet::new(),
            rows: Vec::new(),
            focus: None,
            list: ListState::new(0, ListAlignment::Top, px(LIST_OVERDRAW)),
            scope_head: false,
            status: HashMap::new(),
            status_gen: 0,
            scan_gen: 0,
            folder: Folder::default(),
        };
        ws.focus = ws.repos.first().map(|r| r.path.clone());
        ws.refresh_rows();
        ws
    }

    pub fn replace_repos(&mut self, repos: Vec<FoundRepo>) {
        self.repos = repos;
        self.collapsed
            .retain(|p| self.repos.iter().any(|r| &r.path == p));
        if !self.focus.as_ref().is_some_and(|f| self.find(f).is_some()) {
            self.focus = self.repos.first().map(|r| r.path.clone());
        }
        self.refresh_rows();
    }

    pub fn refresh_rows(&mut self) {
        let mut hidden_below: Option<usize> = None;
        self.rows.clear();
        for (i, r) in self.repos.iter().enumerate() {
            if hidden_below.is_some_and(|d| r.depth > d) {
                continue;
            }
            hidden_below = self.collapsed.contains(&r.path).then_some(r.depth);
            self.rows.push(i);
        }
        let top = self.list.logical_scroll_top();
        self.list.reset(self.rows.len());
        self.list.scroll_to(top);
    }

    pub fn row(&self, i: usize) -> Option<&FoundRepo> {
        self.rows.get(i).and_then(|&r| self.repos.get(r))
    }

    pub fn focused_row(&self) -> Option<usize> {
        let focus = self.focus.as_ref()?;
        (0..self.rows.len()).find(|&i| self.row(i).is_some_and(|r| &r.path == focus))
    }

    pub fn reveal_focus(&self) {
        if let Some(i) = self.focused_row() {
            self.list.scroll_to_reveal_item(i);
        }
    }

    pub fn find(&self, path: &Path) -> Option<&FoundRepo> {
        self.repos.iter().find(|r| recent::same(&r.path, path))
    }

    pub fn toggle(&mut self, path: &Path) {
        if !self.collapsed.remove(path) {
            self.collapsed.insert(path.to_path_buf());
        }
        self.refresh_rows();
    }

    fn reveal(&mut self, path: &Path) {
        let Some(at) = self.repos.iter().position(|r| r.path == path) else {
            return;
        };
        let mut depth = self.repos[at].depth;
        for r in self.repos[..at].iter().rev() {
            if r.depth < depth {
                depth = r.depth;
                self.collapsed.remove(&r.path);
            }
        }
        self.refresh_rows();
    }
}

impl Shell {
    pub fn set_workspace(
        &mut self,
        root: PathBuf,
        repos: Vec<FoundRepo>,
        active: Option<PathBuf>,
        cx: &mut Context<Self>,
    ) {
        let active = if self.chrome.sidebar.folders {
            None
        } else {
            active
        };
        self.close_repo(cx);
        let mut ws = Workspace::new(root, repos);
        let active = active.and_then(|a| ws.find(&a).map(|r| r.path.clone()));
        if let Some(a) = &active {
            ws.focus = Some(a.clone());
            ws.reveal(a);
            ws.reveal_focus();
        }
        self.workspace = Some(ws);
        self.pane = Pane::Branches;
        match active {
            Some(path) => {
                self.open_repo(path, cx);
                self.changes.mode = self.landing_mode(cx);
            }
            None => {
                self.load_workspace_status(cx);
                self.changes.mode = LeftMode::Repos;
                let root = self.workspace.as_ref().map(|w| w.root.clone());
                if let Some(root) = root {
                    self.remember(root, None, cx);
                }
            }
        }
        cx.notify();
    }

    pub fn workspace_name(&self) -> Option<String> {
        let root = &self.workspace.as_ref()?.root;
        Some(root.file_name().map_or_else(
            || root.display().to_string(),
            |n| n.to_string_lossy().into_owned(),
        ))
    }

    pub fn is_active_repo(&self, path: &Path) -> bool {
        self.repo.as_ref().is_some_and(|r| recent::same(r, path))
    }

    pub fn scope_to_head(&mut self, cx: &mut Context<Self>) {
        let Some(ws) = self.workspace.as_mut().filter(|w| w.scope_head) else {
            return;
        };
        ws.scope_head = false;
        let Some(branch) = self.head.branch.clone() else {
            return;
        };
        let key = format!("refs/heads/{branch}");
        if !self.refs.locals.iter().any(|r| r.full == key) {
            return;
        }
        self.branch_sel.set_focus(key.clone());
        self.view = View::Log;
        self.scope_key = key.clone();
        self.load_log(LogScope::Revs(vec![key]), cx);
    }

    pub fn rescan_workspace(&mut self, cx: &mut Context<Self>) {
        let Some(root) = self.workspace.as_ref().map(|w| w.root.clone()) else {
            return;
        };
        let scanned = root.clone();
        let generation = self.workspace.as_mut().map_or(0, |w| {
            w.scan_gen += 1;
            w.scan_gen
        });
        let folder = self.workspace_has_folder();
        let task = cx.background_spawn(async move {
            // The folder became a repository (`git init`): it opens again as one.
            if folder && workspace::is_repo(&scanned) {
                return None;
            }
            let repos = workspace::scan(&scanned);
            Some(if folder {
                workspace::under_folder(&scanned, repos)
            } else {
                repos
            })
        });
        cx.spawn(async move |this, cx| {
            let scanned = task.await;
            let _ = this.update(cx, |shell, cx| {
                let current = |w: &&mut Workspace| w.root == root && w.scan_gen == generation;
                let Some(ws) = shell.workspace.as_mut().filter(current) else {
                    return;
                };
                let Some(repos) = scanned else {
                    shell.open_path(root.clone(), true, cx);
                    return;
                };
                let paths =
                    |list: &[FoundRepo]| list.iter().map(|r| r.path.clone()).collect::<Vec<_>>();
                if paths(&ws.repos) == paths(&repos) {
                    return;
                }
                ws.replace_repos(repos);
                shell.load_workspace_status(cx);
                cx.notify();
            });
        })
        .detach();
    }

    pub fn toggle_workspace_repo(&mut self, path: &Path, cx: &mut Context<Self>) {
        if let Some(ws) = self.workspace.as_mut() {
            ws.toggle(path);
        }
        cx.notify();
    }
}
