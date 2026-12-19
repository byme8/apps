use std::path::Path;
use std::time::Instant;

use gpui::{AppContext, Context, SharedString};

use super::changes_ops::{self, ChangeOp};
use super::cleanup::Cleanup;
use super::dialogs::Dialog;
use super::format;
use super::shell::Shell;
use crate::git::cmd::GitError;
use crate::git::ops::{self, CherryPick, PullMode};

#[derive(Clone, Debug)]
pub enum OpAction {
    Checkout(String),
    CheckoutRemote(String),
    CheckoutDetached(String),
    CherryPick { hash: String, onto: String },
    CherryPickAbort,
    Pull(PullMode),
    Push { branch: String, has_upstream: bool },
    Fetch,
    DeleteLocal { name: String, force: bool },
    DeleteRemote { remote: String, branch: String },
    DeleteMany(Vec<String>),
    Change(ChangeOp),
    RemovePath { rel: String, permanent: bool },
}

#[derive(Debug)]
pub enum Outcome {
    Done(String),
    Failed(String),
    Conflicted(Vec<String>),
    Unmerged(String),
    Committed(String),
}

pub struct Ops {
    pub running: Option<SharedString>,
    pub current: Option<OpAction>,
    pub started: Instant,
    pub note: Option<(String, bool)>,
    pub results: u64,
    pub dialog: Option<Dialog>,
}

pub fn branch_count(n: usize) -> String {
    if n == 1 {
        "1 branch".into()
    } else {
        format!("{n} branches")
    }
}

impl OpAction {
    fn progress(&self) -> String {
        match self {
            OpAction::Checkout(b) | OpAction::CheckoutRemote(b) => format!("Checking out {b}..."),
            OpAction::CheckoutDetached(h) => format!("Checking out {}...", format::short(h)),
            OpAction::CherryPick { hash, .. } => {
                format!("Cherry-picking {}...", format::short(hash))
            }
            OpAction::CherryPickAbort => "Aborting the cherry-pick...".into(),
            OpAction::Pull(_) => "Pulling...".into(),
            OpAction::Push { .. } => "Pushing...".into(),
            OpAction::Fetch => "Fetching...".into(),
            OpAction::DeleteLocal { name, .. } => format!("Deleting {name}..."),
            OpAction::DeleteRemote { remote, branch } => {
                format!("Deleting {branch} from {remote}...")
            }
            OpAction::DeleteMany(names) => format!("Deleting {}...", branch_count(names.len())),
            OpAction::Change(op) => op.progress(),
            OpAction::RemovePath {
                rel,
                permanent: true,
            } => format!("Deleting {rel}..."),
            OpAction::RemovePath { rel, .. } => {
                format!("Moving {rel} to the {}...", crate::worktree::TRASH)
            }
        }
    }
}

pub(super) fn message(e: GitError) -> String {
    e.message.split_whitespace().collect::<Vec<_>>().join(" ")
}

pub(super) fn done(result: Result<(), GitError>, text: String) -> Outcome {
    match result {
        Ok(()) => Outcome::Done(text),
        Err(e) => Outcome::Failed(message(e)),
    }
}

pub fn execute(repo: &Path, action: OpAction) -> Outcome {
    match action {
        OpAction::Change(op) => changes_ops::execute(repo, op),
        OpAction::RemovePath { rel, permanent } => {
            match crate::worktree::remove(repo, &rel, permanent) {
                Ok(()) if permanent => Outcome::Done(format!("Deleted {rel}.")),
                Ok(()) => Outcome::Done(format!("Moved {rel} to the {}.", crate::worktree::TRASH)),
                Err(e) => Outcome::Failed(format!("Could not delete {rel}: {e}.")),
            }
        }
        OpAction::Checkout(b) => done(ops::checkout_branch(repo, &b), format!("Switched to {b}.")),
        OpAction::CheckoutRemote(r) => {
            let local = r.split_once('/').map_or(r.as_str(), |(_, b)| b).to_string();
            done(
                ops::checkout_remote(repo, &r),
                format!("Switched to {local}, tracking {r}."),
            )
        }
        OpAction::CheckoutDetached(h) => done(
            ops::checkout_detached(repo, &h),
            format!("Checked out {} (detached).", format::short(&h)),
        ),
        OpAction::CherryPick { hash, onto } => match ops::cherry_pick(repo, &hash) {
            Ok(CherryPick::Applied) => Outcome::Done(format!(
                "Cherry-picked {} onto {onto}.",
                format::short(&hash)
            )),
            Ok(CherryPick::Conflicted(paths)) => Outcome::Conflicted(paths),
            Err(e) => Outcome::Failed(message(e)),
        },
        OpAction::CherryPickAbort => {
            done(ops::cherry_pick_abort(repo), "Cherry-pick aborted.".into())
        }
        OpAction::Pull(mode) => {
            let how = match mode {
                PullMode::FastForward => "fast-forward",
                PullMode::Rebase => "rebase",
                PullMode::Merge => "merge",
            };
            done(ops::pull(repo, mode), format!("Pulled with {how}."))
        }
        OpAction::Push {
            branch,
            has_upstream,
        } => done(
            ops::push(repo, &branch, has_upstream),
            format!("Pushed {branch}."),
        ),
        OpAction::Fetch => done(ops::fetch_prune(repo), "Fetched and pruned.".into()),
        OpAction::DeleteLocal { name, force } => match ops::delete_local(repo, &name, force) {
            Ok(()) => Outcome::Done(format!("Deleted branch {name}.")),
            Err(e) if !force && ops::is_unmerged_error(&e) => Outcome::Unmerged(name),
            Err(e) => Outcome::Failed(message(e)),
        },
        OpAction::DeleteRemote { remote, branch } => done(
            ops::delete_remote(repo, &remote, &branch),
            format!("Deleted {branch} from {remote}."),
        ),
        OpAction::DeleteMany(names) => {
            let mut failed = Vec::new();
            for name in &names {
                if let Err(e) = ops::delete_local(repo, name, false) {
                    failed.push(format!("{name}: {}", message(e)));
                }
            }
            let deleted = names.len() - failed.len();
            if failed.is_empty() {
                Outcome::Done(format!("Deleted {}.", branch_count(deleted)))
            } else {
                Outcome::Failed(format!(
                    "Deleted {}; {} could not be deleted. {}",
                    branch_count(deleted),
                    failed.len(),
                    failed.join(" ")
                ))
            }
        }
    }
}

impl Shell {
    pub fn busy(&self) -> bool {
        self.ops.running.is_some()
    }

    pub fn run_op(&mut self, action: OpAction, cx: &mut Context<Self>) {
        let Some(repo) = self.repo.clone() else {
            return;
        };
        if self.busy() || (self.plain_folder() && !matches!(action, OpAction::RemovePath { .. })) {
            return;
        }
        self.ops.running = Some(action.progress().into());
        self.ops.current = Some(action.clone());
        self.ops.started = Instant::now();
        self.ops.note = None;
        let target = repo.clone();
        let task = cx.background_spawn(async move { execute(&target, action) });
        cx.spawn(async move |this, cx| {
            let outcome = task.await;
            let _ = this.update(cx, |shell, cx| shell.finish_op(&repo, outcome, cx));
        })
        .detach();
        cx.notify();
    }

    fn finish_op(&mut self, repo: &Path, outcome: Outcome, cx: &mut Context<Self>) {
        self.ops.running = None;
        let action = self.ops.current.take();
        let removed = matches!(action, Some(OpAction::RemovePath { .. }));
        let op = action.and_then(|a| super::history::failed_op(&a, &outcome));
        self.history.operation_done(repo, op);
        self.ops.results += 1;
        if self.repo.as_deref() != Some(repo) {
            cx.notify();
            return;
        }
        match outcome {
            Outcome::Done(text) => self.ops.note = Some((text, false)),
            Outcome::Failed(text) => self.ops.note = Some((text, true)),
            Outcome::Committed(text) => {
                self.ops.note = Some((text, false));
                self.clear_commit_message(cx);
            }
            Outcome::Conflicted(paths) => {
                let n = paths.len();
                let note = match n {
                    0 => "Nothing to apply; the cherry-pick is still in progress.".into(),
                    1 => "The cherry-pick stopped with conflicts in 1 file.".into(),
                    _ => format!("The cherry-pick stopped with conflicts in {n} files."),
                };
                self.ops.note = Some((note, true));
                self.ops.dialog = Some(Dialog::Conflict(paths));
            }
            Outcome::Unmerged(name) => {
                self.ops.note =
                    Some((format!("{name} is not fully merged, so it was kept."), true));
                self.ops.dialog = Some(Dialog::Confirm {
                    title: format!("Delete {name} anyway?"),
                    body: format!(
                        "{name} has commits that are not merged anywhere. Deleting it loses them unless another branch or tag points at them."
                    ),
                    confirm: "Delete anyway".into(),
                    danger: true,
                    action: OpAction::DeleteLocal { name, force: true },
                });
            }
        }
        if matches!(self.ops.dialog, Some(Dialog::Cleanup(_))) {
            self.ops.dialog = Some(Dialog::Cleanup(Cleanup::default()));
            self.load_cleanup(cx);
        }
        self.refresh(cx);
        if removed {
            self.reload_files(cx);
            self.search_files_changed(cx);
        }
        cx.notify();
    }
}
