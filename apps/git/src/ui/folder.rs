use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};

use gpui::{AppContext, Context, ScrollHandle, Window};

use super::changes::{Group, LeftMode, RowKey};
use super::shell::Shell;
use crate::git::batch::{self, BatchKind, RepoResult};
use crate::git::history::Op;
use crate::git::ops::PullMode;
use crate::recent;

#[derive(Default)]
pub struct Folder {
    pub tabs: HashMap<PathBuf, LeftMode>,
    pub results: HashMap<PathBuf, RepoResult>,
    pub running: HashSet<PathBuf>,
    pub batch: Option<(BatchKind, usize)>,
    pub scroll: ScrollHandle,
}

fn verb(kind: BatchKind) -> String {
    match kind {
        BatchKind::Fetch => "Fetching".into(),
        BatchKind::Pull(PullMode::FastForward) => "Pulling".into(),
        BatchKind::Pull(mode) => format!("Pulling ({})", batch::mode_word(mode)),
        BatchKind::Push => "Pushing".into(),
    }
}

fn outcome(kind: BatchKind, results: &[&RepoResult]) -> (String, bool) {
    let count = |f: fn(&RepoResult) -> bool| results.iter().filter(|r| f(r)).count();
    let done = count(|r| matches!(r, RepoResult::Done(_)));
    let skipped = count(|r| matches!(r, RepoResult::Skipped(_)));
    let failed = count(|r| matches!(r, RepoResult::Failed(_)));
    let word = match kind {
        BatchKind::Fetch => "Fetched",
        BatchKind::Pull(_) => "Pulled",
        BatchKind::Push => "Pushed",
    };
    let mut parts = vec![format!("{word} {done}")];
    if skipped > 0 {
        parts.push(format!("{skipped} skipped"));
    }
    if failed > 0 {
        parts.push(format!("{failed} failed"));
    }
    (format!("{}.", parts.join(" · ")), failed > 0)
}

impl Shell {
    pub fn at_folder(&self) -> bool {
        self.workspace.is_some() && (self.repo.is_none() || self.changes.mode == LeftMode::Repos)
    }

    fn remember_tab(&mut self) {
        let mode = self.changes.mode;
        if let (Some(repo), Some(ws)) = (self.repo.clone(), self.workspace.as_mut())
            && mode != LeftMode::Repos
        {
            ws.folder.tabs.insert(repo, mode);
        }
    }

    pub fn enter_repo(
        &mut self,
        path: PathBuf,
        tab: Option<LeftMode>,
        file: Option<String>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if let Some(ws) = self.workspace.as_mut() {
            ws.focus = Some(path.clone());
            if ws.find(&path).is_some_and(|r| !r.opens()) {
                ws.toggle(&path);
                cx.notify();
                return;
            }
        }
        self.remember_tab();
        let current = Some(self.changes.mode).filter(|m| *m != LeftMode::Repos);
        let chosen = tab.or(current);
        if !self.is_active_repo(&path) {
            self.open_repo(path.clone(), cx);
            if !self.is_active_repo(&path) {
                return;
            }
            self.changes.tabs.mode_chosen = chosen.is_some();
            if let Some(ws) = self.workspace.as_mut() {
                ws.scope_head = true;
                ws.reveal_focus();
            }
        }
        let remembered = self
            .workspace
            .as_ref()
            .and_then(|w| w.folder.tabs.get(&path).copied());
        let mode = chosen.or(remembered).unwrap_or(LeftMode::Branches);
        if let Some(path) = file {
            let key = RowKey {
                group: Group::Changes,
                path,
            };
            let found = self
                .changes
                .file_keys()
                .into_iter()
                .find(|k| k.path == key.path);
            match found {
                Some(key) => self.select_change(key, cx),
                None => self.changes.sel = Some(key),
            }
        }
        self.set_left_mode(mode, window, cx);
    }

    pub fn back_to_folder(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let nothing_to_choose = self.repo.is_some() && !self.several_repos();
        if self.workspace.is_none() || nothing_to_choose || self.changes.mode == LeftMode::Repos {
            return;
        }
        self.remember_tab();
        self.open_section(LeftMode::Repos);
        let active = self.repo.clone();
        if let Some(ws) = self.workspace.as_mut() {
            ws.focus = active.clone().or(ws.focus.take());
            ws.reveal_focus();
        }
        self.load_workspace_status(cx);
        self.set_left_mode(LeftMode::Repos, window, cx);
    }

    pub fn run_batch(&mut self, kind: BatchKind, only: Option<PathBuf>, cx: &mut Context<Self>) {
        if self.busy() {
            return;
        }
        let Some(ws) = self.workspace.as_mut() else {
            return;
        };
        let jobs: Vec<_> = ws
            .repos
            .iter()
            .filter(|r| r.opens())
            .filter(|r| only.as_ref().is_none_or(|o| recent::same(o, &r.path)))
            .map(|r| {
                (
                    r.path.clone(),
                    ws.status.get(&r.path).cloned().unwrap_or_default(),
                )
            })
            .collect();
        if jobs.is_empty() {
            return;
        }
        for (path, _) in &jobs {
            ws.folder.results.remove(path);
        }
        ws.folder.running = jobs.iter().map(|(p, _)| p.clone()).collect();
        ws.folder.batch = Some((kind, jobs.len()));
        self.ops.note = None;
        self.ops.started = std::time::Instant::now();
        self.batch_progress();
        for (path, status) in jobs {
            let task = cx.background_spawn({
                let path = path.clone();
                async move { batch::run(&path, kind, &status) }
            });
            cx.spawn(async move |this, cx| {
                let result = task.await;
                let _ = this.update(cx, |shell, cx| shell.batch_done(path, result, cx));
            })
            .detach();
        }
        cx.notify();
    }

    fn batch_progress(&mut self) {
        let Some(f) = self.workspace.as_ref().map(|w| &w.folder) else {
            return;
        };
        let Some((kind, total)) = f.batch else {
            return;
        };
        let done = total - f.running.len();
        self.ops.running = Some(format!("{} {done} of {total}...", verb(kind)).into());
    }

    fn batch_done(&mut self, path: PathBuf, result: RepoResult, cx: &mut Context<Self>) {
        let Some(ws) = self.workspace.as_mut() else {
            return;
        };
        if !ws.folder.running.remove(&path) {
            return;
        }
        let pulled = matches!(ws.folder.batch, Some((BatchKind::Pull(_), _)));
        let failed = pulled && matches!(result, RepoResult::Failed(_));
        self.history
            .operation_done(&path, failed.then_some(Op::Pull));
        ws.folder.results.insert(path, result);
        if !ws.folder.running.is_empty() {
            self.batch_progress();
            cx.notify();
            return;
        }
        let Some((kind, _)) = ws.folder.batch.take() else {
            return;
        };
        let results: Vec<&RepoResult> = ws.folder.results.values().collect();
        self.ops.note = Some(outcome(kind, &results));
        self.ops.running = None;
        self.ops.results += 1;
        self.refresh(cx);
        if self.repo.is_none() {
            self.load_workspace_status(cx);
        }
        cx.notify();
    }

    pub fn repo_result(&self, path: &Path) -> Option<&RepoResult> {
        self.workspace.as_ref()?.folder.results.get(path)
    }

    pub fn repo_running(&self, path: &Path) -> bool {
        self.workspace
            .as_ref()
            .is_some_and(|w| w.folder.running.contains(path))
    }
}
