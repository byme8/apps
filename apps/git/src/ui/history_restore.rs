use std::path::PathBuf;
use std::sync::Arc;
use std::time::Instant;

use gpui::{AppContext, Context, Window};

use super::dialogs::Dialog;
use super::format;
use super::history::now;
use super::ops_ui::message;
use super::path_tree::leaf_name;
use super::shell::Shell;
use crate::git::cmd::GitError;
use crate::git::history::{History, Kind, Known, Op};
use crate::git::history_compare::{self, Context as CompareContext};
use crate::git::history_restore::{Plan, Refusal, Target, plan};
use crate::git::history_scan;
use crate::git::history_write::{self, Report};
use crate::tabs_state;

const CHANGED: &str = "Nothing was restored: the files changed meanwhile. Try again.";
const UNSETTLED: &str = "Nothing was restored: git is working in this repository. Try again.";

#[derive(Clone)]
pub struct Restore {
    pub root: PathBuf,
    pub target: Target,
    pub plan: Plan,
    pub when: String,
    pub lose: bool,
    seen: Option<u64>,
}

impl Restore {
    pub fn chosen(&self) -> Plan {
        match self.lose {
            true => self.plan.clone(),
            false => self.plan.without_lost(),
        }
    }
}

fn when(history: &History, target: &Target) -> Option<String> {
    let time = |id: u64| Some(format::time_of_day(history.step(id)?.time));
    match target {
        Target::File { step, before, .. } => {
            Some(if *before { "before " } else { "" }.to_string() + &time(*step)?)
        }
        Target::Step(id) => time(*id),
        Target::Start(_) => Some(format::time_of_day(history.start)),
    }
}

fn label(report: &Report) -> String {
    match report.done.as_slice() {
        [one] => format!("Restored {}", leaf_name(&one.change.path)),
        all => format!("Restored {}", format::files(all.len())),
    }
}

impl Shell {
    pub fn restore_plan(&self, target: &Target) -> Result<Plan, String> {
        if self.busy() {
            return Err("Wait for the running operation to finish".into());
        }
        let gone = "This step is no longer in the history.";
        let history = self.open_history().ok_or(gone)?;
        plan(history, target).map_err(|e| match e {
            Refusal::Gone => gone.into(),
            Refusal::Because(text) => text,
        })
    }

    pub fn ask_restore(&mut self, target: Target, window: &mut Window, cx: &mut Context<Self>) {
        if self.busy() {
            return;
        }
        let plan = match self.restore_plan(&target) {
            Ok(plan) => plan,
            Err(text) => {
                self.ops.note = Some((format!("Nothing was restored. {text}"), true));
                return cx.notify();
            }
        };
        let (Some(root), Some(history)) = (self.repo.clone(), self.open_history()) else {
            return;
        };
        let Some(when) = when(history, &target) else {
            return;
        };
        let dialog = Dialog::Restore(Restore {
            root,
            target,
            plan,
            when,
            lose: false,
            seen: history.steps.last().map(|s| s.id),
        });
        self.ask(dialog, window, cx);
    }

    pub fn toggle_restore_lost(&mut self, cx: &mut Context<Self>) {
        if let Some(Dialog::Restore(r)) = &mut self.ops.dialog {
            r.lose = !r.lose;
            cx.notify();
        }
    }

    pub fn restore(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(Dialog::Restore(asked)) = &self.ops.dialog else {
            return;
        };
        let asked = asked.clone();
        self.close_overlay(window, cx);
        if self.busy() || self.repo.as_ref() != Some(&asked.root) || asked.chosen().is_empty() {
            return;
        }
        let key = tabs_state::key(&asked.root);
        let Some(entry) = self.history.of.get_mut(&key) else {
            return;
        };
        let known = entry.history.as_ref().map(|h| h.known.clone());
        let away = std::mem::take(&mut entry.away);
        let op = entry.op.clone();
        self.ops.running = Some("Restoring...".into());
        self.ops.started = Instant::now();
        self.ops.note = None;
        let time = now();
        let root = asked.root.clone();
        let task = cx.background_spawn(async move {
            let scan = history_scan::read(&root)?;
            let context = CompareContext { op, away };
            history_compare::compare(&root, known.as_deref(), scan, context)
        });
        cx.spawn(async move |this, cx| {
            let compared = task.await;
            let ready = this.update(cx, |shell, _| {
                let failure = match &compared {
                    Err(e) => failed(e.clone()),
                    Ok(_) => UNSETTLED.into(),
                };
                if shell.history.settle(&key, time, compared) {
                    return shell.ready_to_restore(&asked);
                }
                if let Some(entry) = shell.history.of.get_mut(&key) {
                    entry.away |= away;
                }
                Err(failure)
            });
            let (plan, known) = match ready {
                Ok(Ok(ready)) => ready,
                Ok(Err(text)) => {
                    let _ = this.update(cx, |s, cx| s.restored(&asked, Err(text), cx));
                    return;
                }
                Err(_) => return,
            };
            let root = asked.root.clone();
            let written =
                cx.background_spawn(async move { history_write::apply(&root, &plan, &known) });
            let result = written.await.map_err(failed);
            let _ = this.update(cx, |s, cx| s.restored(&asked, result, cx));
        })
        .detach();
        cx.notify();
    }

    fn ready_to_restore(&self, asked: &Restore) -> Result<(Plan, Arc<Known>), String> {
        let history = self.open_history().ok_or(CHANGED)?;
        let newer = |id: u64| asked.seen.is_none_or(|seen| id > seen);
        let switched = history
            .steps
            .iter()
            .any(|s| newer(s.id) && s.kind == Kind::Git);
        let fresh = plan(history, &asked.target).ok().filter(|_| !switched);
        let fresh = fresh.filter(|p| p.same(&asked.plan)).ok_or(CHANGED)?;
        let known = history.known.clone();
        let plan = Restore {
            plan: fresh,
            ..asked.clone()
        }
        .chosen();
        Ok((plan, known))
    }

    fn restored(
        &mut self,
        asked: &Restore,
        result: Result<Report, String>,
        cx: &mut Context<Self>,
    ) {
        self.ops.running = None;
        let (op, note) = match result {
            Err(text) => (None, (text, true)),
            Ok(report) => {
                let mut text = match report.done.is_empty() {
                    true => "Nothing was restored.".to_string(),
                    false => format!("{}.", label(&report)),
                };
                if !report.failed.is_empty() {
                    text += &format!(" Not restored: {}.", report.failed.join(", "));
                }
                let label = format!("{} to {}", label(&report), asked.when);
                let failed = !report.failed.is_empty();
                let files = report.done;
                let op = (!files.is_empty()).then_some(Op::Restore { label, files });
                (op, (text, failed))
            }
        };
        self.history.operation_done(&asked.root, op);
        self.ops.results += 1;
        self.ops.note = Some(note);
        self.search_files_changed(cx);
        self.reload_files(cx);
        self.refresh(cx);
        self.rebuild_history(cx);
        cx.notify();
    }
}

fn failed(e: GitError) -> String {
    format!("Nothing was restored: {}", message(e))
}
