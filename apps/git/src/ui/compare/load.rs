use std::collections::HashSet;
use std::path::Path;

use gpui::{AppContext, Context, Task};

use crate::git::changes::{self, DiffMode as ChangeMode, FileChange};
use crate::git::compare::{self, Comparison};
use crate::git::merge::{self, MergePrediction};
use crate::git::record::Commit;
use crate::git::sides;

use super::order;
use super::tree::Row;
use super::view::CompareView;

pub(super) enum Slot<T> {
    Loading,
    Ready(T),
    Failed(String),
}

impl<T> Slot<T> {
    pub fn ready(&self) -> Option<&T> {
        match self {
            Slot::Ready(v) => Some(v),
            _ => None,
        }
    }

    pub fn loading(&self) -> bool {
        matches!(self, Slot::Loading)
    }

    fn from(r: Result<T, String>) -> Self {
        r.map_or_else(Slot::Failed, Slot::Ready)
    }
}

pub(super) struct CommitRow {
    pub commit: Commit,
    pub equivalent: bool,
}

pub(super) struct Changes {
    pub files: Vec<FileChange>,
    pub base: Option<String>,
    pub mode: ChangeMode,
    pub forkless: bool,
}

type Sides = (Comparison, HashSet<String>);

fn changes(repo: &Path, a: &str, b: &str, wanted: ChangeMode) -> Result<Changes, String> {
    let base = compare::merge_base(repo, a, b).map_err(|e| e.message)?;
    let forkless = base.is_none();
    let mode = if forkless { ChangeMode::Now } else { wanted };
    let files = changes::changed_files(repo, a, b, mode).map_err(|e| e.message)?;
    let base = base.filter(|_| mode == ChangeMode::SinceMergeBase);
    Ok(Changes {
        files,
        base,
        mode,
        forkless,
    })
}

impl CompareView {
    fn job<T: Send + 'static>(
        &self,
        cx: &mut Context<Self>,
        stamp: fn(&CompareView) -> u64,
        work: impl FnOnce() -> T + Send + 'static,
        put: impl FnOnce(&mut CompareView, T, &mut Context<Self>) + 'static,
    ) -> Task<()> {
        let at = stamp(self);
        cx.spawn(async move |this, cx| {
            let value = cx.background_spawn(async move { work() }).await;
            let _ = this.update(cx, |this, cx| {
                if stamp(this) == at {
                    put(this, value, cx);
                    cx.notify();
                }
            });
        })
    }

    pub(super) fn reload(&mut self, cx: &mut Context<Self>) {
        let Some((a, b)) = self.refs.clone() else {
            return;
        };
        self.generation += 1;
        self.comparison = Slot::Loading;
        self.prediction = Slot::Loading;
        self.a_rows.clear();
        self.b_rows.clear();
        self.sync_commit_lists();
        let (repo, ra, rb) = (self.repo.clone(), a.clone(), b.clone());
        let sides = self.job(
            cx,
            |v| v.generation,
            move || -> Result<Sides, String> {
                let comparison = compare::compare(&repo, &ra, &rb).map_err(|e| e.message)?;
                let left = if comparison.equivalent.is_empty() {
                    HashSet::new()
                } else {
                    sides::left_only(&repo, &ra, &rb).map_err(|e| e.message)?
                };
                Ok((comparison, left))
            },
            |this, result, _| {
                if let Ok((comparison, left)) = &result {
                    (this.a_rows, this.b_rows) = order::split(comparison, left);
                }
                this.comparison = Slot::from(result.map(|(c, _)| c));
                this.sync_commit_lists();
            },
        );
        let (repo, ra, rb) = (self.repo.clone(), a, b);
        let prediction = self.job(
            cx,
            |v| v.generation,
            move || merge::predict(&repo, &ra, &rb).map_err(|e| e.message),
            |this, result: Result<MergePrediction, String>, cx| {
                this.prediction = Slot::from(result);
                this.rebuild_rows();
                this.select_first_file();
                this.refresh_selection(cx);
            },
        );
        self.tasks = vec![sides, prediction];
        self.reload_files(cx);
    }

    pub(super) fn reload_files(&mut self, cx: &mut Context<Self>) {
        let Some((a, b)) = self.refs.clone() else {
            return;
        };
        self.files_generation += 1;
        self.files = Slot::Loading;
        self.rebuild_rows();
        let (repo, mode) = (self.repo.clone(), self.mode);
        self.files_task = Some(self.job(
            cx,
            |v| v.files_generation,
            move || changes(&repo, &a, &b, mode),
            |this, result, cx| {
                if let Ok(c) = &result {
                    this.mode = c.mode;
                    this.forkless = c.forkless;
                }
                this.files = Slot::from(result);
                this.rebuild_rows();
                this.select_first_file();
                this.refresh_selection(cx);
            },
        ));
    }

    fn select_first_file(&mut self) {
        // Conflict rows precede the file tree and can arrive after the file list.
        if self.selected.is_some() || self.prediction.loading() || self.files.loading() {
            return;
        }
        let first = self.rows.iter().enumerate().find_map(|(i, r)| match r {
            Row::File { group, path, .. } => Some((i, *group, path.clone())),
            _ => None,
        });
        if let Some((i, group, path)) = first {
            self.tree_cursor = Some(i);
            self.selected = Some((group, path));
        }
    }

    pub(super) fn busy(&self) -> bool {
        self.refs.is_some()
            && (self.comparison.loading() || self.prediction.loading() || self.files.loading())
    }
}
