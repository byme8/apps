use std::sync::atomic::{AtomicU64, Ordering};
use std::time::Instant;

use gpui::{AppContext, Context, Window};

use super::dialogs::Dialog;
use super::shell::Shell;
use crate::git::cmd::GitResult;
use crate::git::flow_merge::{self, Merged, Report, StopReason};
use crate::git::flow_plan::{self, Step};
use crate::git::history::Op;

pub struct Propagate {
    pub title: String,
    pub plan: Option<Result<Vec<Step>, String>>,
    pub report: Option<Report>,
    pub generation: u64,
}

static PLAN_GEN: AtomicU64 = AtomicU64::new(0);

impl Propagate {
    pub fn pending(&self) -> usize {
        match &self.plan {
            Some(Ok(steps)) => steps.iter().filter(|s| s.commits_brought > 0).count(),
            _ => 0,
        }
    }

    pub fn pairs(&self) -> Vec<(String, String)> {
        match &self.plan {
            Some(Ok(steps)) => steps
                .iter()
                .map(|s| (s.from.clone(), s.to.clone()))
                .collect(),
            _ => Vec::new(),
        }
    }
}

pub fn steps_label(n: usize) -> String {
    if n == 1 {
        "1 step".into()
    } else {
        format!("{n} steps")
    }
}

pub fn moved(report: &Report) -> usize {
    report
        .merged
        .iter()
        .filter(|m| m.2 != Merged::UpToDate)
        .count()
}

pub fn summary(report: &Report) -> (String, bool) {
    let moved = moved(report);
    let done = if moved == 0 && report.stopped.is_some() {
        "Nothing was merged.".to_string()
    } else {
        format!("Merged {}.", steps_label(moved))
    };
    match &report.stopped {
        None => (done, false),
        Some(stop) => {
            let why = match &stop.reason {
                StopReason::Conflicts(paths) if paths.is_empty() => "it has conflicts".to_string(),
                StopReason::Conflicts(paths) => format!("of conflicts in {}", paths.join(", ")),
                StopReason::Failed(e) => e.split_whitespace().collect::<Vec<_>>().join(" "),
            };
            let because = if matches!(stop.reason, StopReason::Conflicts(_)) {
                "because "
            } else {
                ": "
            };
            (
                format!(
                    "{done} Stopped at {} → {}{because}{why}.",
                    stop.from, stop.to
                ),
                true,
            )
        }
    }
}

impl Shell {
    pub fn propagate(&self) -> Option<&Propagate> {
        match &self.ops.dialog {
            Some(Dialog::Propagate(p)) => Some(p),
            _ => None,
        }
    }

    fn propagate_mut(&mut self) -> Option<&mut Propagate> {
        match &mut self.ops.dialog {
            Some(Dialog::Propagate(p)) => Some(p),
            _ => None,
        }
    }

    pub fn open_propagate(&mut self, start: String, window: &mut Window, cx: &mut Context<Self>) {
        let Some(flow) = self.flow.flow().cloned() else {
            return;
        };
        let title = format!("Propagate from {start}");
        self.open_plan(title, window, cx, move |repo| {
            flow_plan::plan(repo, &flow, &start)
        });
    }

    pub fn open_manual_merge(
        &mut self,
        from: String,
        to: String,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let title = format!("Merge {from} into {to}");
        let pairs = vec![(from, to)];
        self.open_plan(title, window, cx, move |repo| {
            flow_plan::plan_pairs(repo, &pairs)
        });
    }

    fn open_plan(
        &mut self,
        title: String,
        window: &mut Window,
        cx: &mut Context<Self>,
        make: impl FnOnce(&std::path::Path) -> GitResult<Vec<Step>> + Send + 'static,
    ) {
        let Some(repo) = self.repo.clone() else {
            return;
        };
        self.chrome.picker = None;
        let generation = PLAN_GEN.fetch_add(1, Ordering::Relaxed) + 1;
        let dialog = Propagate {
            title,
            plan: None,
            report: None,
            generation,
        };
        self.ask(Dialog::Propagate(dialog), window, cx);
        let task = cx.background_spawn(async move { make(&repo) });
        cx.spawn(async move |this, cx| {
            let plan = task.await;
            let _ = this.update(cx, |shell, cx| {
                if let Some(p) = shell.propagate_mut()
                    && p.generation == generation
                {
                    p.plan = Some(plan.map_err(|e| e.message));
                }
                cx.notify();
            });
        })
        .detach();
    }

    pub fn run_propagate(&mut self, cx: &mut Context<Self>) {
        let Some(repo) = self.repo.clone() else {
            return;
        };
        let Some(p) = self.propagate() else {
            return;
        };
        if self.busy() || p.pending() == 0 || p.report.is_some() {
            return;
        }
        let pairs = p.pairs();
        let generation = p.generation;
        self.ops.running = Some(format!("Merging {}...", steps_label(p.pending())).into());
        self.ops.started = Instant::now();
        self.ops.note = None;
        let target = repo.clone();
        let task = cx.background_spawn(async move { flow_merge::run(&target, &pairs) });
        cx.spawn(async move |this, cx| {
            let report = task.await;
            let _ = this.update(cx, |shell, cx| {
                shell.ops.running = None;
                let op = report.stopped.is_some().then_some(Op::Merge);
                shell.history.operation_done(&repo, op);
                shell.ops.results += 1;
                if shell.repo.as_ref() != Some(&repo) {
                    cx.notify();
                    return;
                }
                shell.ops.note = Some(summary(&report));
                if let Some(p) = shell.propagate_mut()
                    && p.generation == generation
                {
                    p.report = Some(report);
                }
                shell.refresh(cx);
                cx.notify();
            });
        })
        .detach();
        cx.notify();
    }
}
