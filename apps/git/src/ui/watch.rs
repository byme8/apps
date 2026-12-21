use std::path::PathBuf;
use std::time::{Duration, Instant};

use futures::StreamExt;
use futures::channel::mpsc::unbounded;
use gpui::{AppContext, Context, Task};
use notify::RecommendedWatcher;

use super::repo_load::scope_for;
use super::shell::Shell;
use crate::git::refs::Refs;
use crate::git::repo::Head;
use crate::git::watch::{self, Change};

const QUIET: Duration = Duration::from_millis(300);
const MAX_WAIT: Duration = Duration::from_secs(2);

pub struct RepoWatch {
    pub repo: PathBuf,
    pub error: Option<String>,
    _watching: Option<(RecommendedWatcher, Task<()>)>,
}

impl Shell {
    pub fn sync_watch(&mut self, cx: &mut Context<Self>) {
        let repo = self.repo.clone().filter(|_| !self.plain_folder());
        if self.watch.as_ref().map(|w| &w.repo) == repo.as_ref() {
            return;
        }
        self.watch = repo.map(|repo| {
            let (watching, error) = match start(repo.clone(), cx) {
                Ok(watching) => (Some(watching), None),
                Err(e) => (None, Some(format!("the folder cannot be watched: {e}"))),
            };
            RepoWatch {
                repo,
                error,
                _watching: watching,
            }
        });
    }

    pub fn retry_watch(&mut self) {
        if self.watch.as_ref().is_some_and(|w| w.error.is_some()) {
            self.watch = None;
        }
    }

    pub fn catch_up(&mut self, cx: &mut Context<Self>) {
        if self.busy() {
            return;
        }
        self.rescan_workspace(cx);
        if self.repo.is_none() {
            self.load_workspace_status(cx);
            return;
        }
        self.retry_watch();
        if !self.refresh_plain(cx) {
            self.catching_up = true;
            self.changes.reload = true;
            self.load_meta(cx);
            self.reload_files(cx);
        }
        self.search_files_changed(cx);
    }

    pub fn take_moved(&mut self, head: &Head, refs: &Refs) -> bool {
        std::mem::take(&mut self.catching_up)
            && self.changes.loaded
            && (self.head != *head || self.refs != *refs)
    }

    pub fn reload_history(&mut self, cx: &mut Context<Self>) {
        self.reload_log(scope_for(&self.scope_key), cx);
        if let (Some(compare), Some(_)) = (self.compare.clone(), &self.compare_refs) {
            compare.update(cx, |view, cx| view.refresh(cx));
        }
    }

    fn on_disk_change(&mut self, change: Change, cx: &mut Context<Self>) {
        if self.busy() {
            return;
        }
        match change {
            Change::None => return,
            Change::GitState => self.refresh(cx),
            Change::WorkTree => {
                self.changes.reload = true;
                self.load_meta(cx);
            }
        }
        self.search_files_changed(cx);
        self.reload_files(cx);
    }
}

fn start(repo: PathBuf, cx: &mut Context<Shell>) -> notify::Result<(RecommendedWatcher, Task<()>)> {
    let (tx, mut rx) = unbounded();
    let watcher = watch::watch(&repo, tx)?;
    let watched = repo;
    let task = cx.spawn(async move |this, cx| {
        while let Some(first) = rx.next().await {
            let mut paths = vec![first];
            let started = Instant::now();
            loop {
                cx.background_executor().timer(QUIET).await;
                let before = paths.len();
                while let Ok(path) = rx.try_recv() {
                    paths.push(path);
                }
                if paths.len() == before || started.elapsed() >= MAX_WAIT {
                    break;
                }
            }
            let repo = watched.clone();
            let change = cx
                .background_spawn(async move { watch::classify(&repo, paths) })
                .await
                .unwrap_or(Change::WorkTree);
            if this
                .update(cx, |shell, cx| shell.on_disk_change(change, cx))
                .is_err()
            {
                break;
            }
        }
    });
    Ok((watcher, task))
}
