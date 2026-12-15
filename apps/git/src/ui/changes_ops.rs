use std::path::Path;

use gpui::{AppContext, Context, Entity, Window};
use ui_kit_gpui::text_field::TextField;

use super::changes::{Group, RowKey};
use super::dialogs::Dialog;
use super::format;
use super::ops_ui::{OpAction, Outcome, done, message};
use super::shell::Shell;
use crate::git::stage;
use crate::git::status::Entry;

pub const MESSAGE_LINES: (usize, usize) = (1, 6);
pub const DESCRIPTION_LINES: (usize, usize) = (3, 8);

pub fn commit_field(
    placeholder: &str,
    label: &str,
    lines: (usize, usize),
    cx: &mut Context<Shell>,
) -> Entity<TextField> {
    let (placeholder, label) = (placeholder.to_string(), label.to_string());
    cx.new(|cx| {
        TextField::new(cx)
            .multiline(lines.0, lines.1)
            .with_placeholder(placeholder)
            .with_label(label)
    })
}

#[derive(Clone, Debug)]
pub enum ChangeOp {
    Stage(Vec<String>),
    Unstage(Vec<String>),
    Discard(Vec<String>),
    Delete(Vec<String>),
    Commit(String),
}

impl ChangeOp {
    pub fn progress(&self) -> String {
        match self {
            ChangeOp::Stage(p) => format!("Staging {}...", format::files(p.len())),
            ChangeOp::Unstage(p) => format!("Unstaging {}...", format::files(p.len())),
            ChangeOp::Discard(p) => format!("Discarding changes in {}...", format::files(p.len())),
            ChangeOp::Delete(p) => format!("Deleting {}...", format::files(p.len())),
            ChangeOp::Commit(_) => "Committing...".into(),
        }
    }
}

pub fn execute(repo: &Path, op: ChangeOp) -> Outcome {
    match op {
        ChangeOp::Stage(p) => done(
            stage::stage(repo, &p),
            format!("Staged {}.", format::files(p.len())),
        ),
        ChangeOp::Unstage(p) => done(
            stage::unstage(repo, &p),
            format!("Unstaged {}.", format::files(p.len())),
        ),
        ChangeOp::Discard(p) => done(
            stage::discard(repo, &p),
            format!("Discarded changes in {}.", format::files(p.len())),
        ),
        ChangeOp::Delete(p) => done(
            stage::delete_untracked(repo, &p),
            format!("Deleted {}.", format::files(p.len())),
        ),
        ChangeOp::Commit(text) => match stage::commit(repo, &text) {
            Ok(()) => {
                let subject = text.lines().next().unwrap_or_default();
                Outcome::Committed(format!("Committed \"{subject}\"."))
            }
            Err(e) => Outcome::Failed(message(e)),
        },
    }
}

fn paths(group: Group, e: &Entry) -> Vec<String> {
    let mut paths = vec![e.path.clone()];
    if group == Group::Staged {
        paths.extend(e.old_path.clone());
    }
    paths
}

impl Shell {
    fn run_change(&mut self, op: ChangeOp, cx: &mut Context<Self>) {
        self.run_op(OpAction::Change(op), cx);
    }

    pub fn toggle_stage(&mut self, key: &RowKey, cx: &mut Context<Self>) {
        let Some(e) = self.changes.entry(key).cloned() else {
            return;
        };
        let p = paths(key.group, &e);
        let op = if key.group == Group::Staged {
            ChangeOp::Unstage(p)
        } else {
            ChangeOp::Stage(p)
        };
        self.run_change(op, cx);
    }

    pub fn stage_and_next(&mut self, key: RowKey, cx: &mut Context<Self>) {
        if self.busy() || self.changes.entry(&key).is_none() {
            return;
        }
        let keys = self.changes.file_keys();
        if let Some(at) = keys.iter().position(|k| *k == key) {
            let next = keys
                .get(at + 1)
                .or_else(|| at.checked_sub(1).and_then(|i| keys.get(i)));
            if let Some(next) = next.cloned() {
                self.select_change(next, cx);
            }
        }
        self.toggle_stage(&key, cx);
    }

    pub fn stage_group(&mut self, group: Group, cx: &mut Context<Self>) {
        let p: Vec<String> = self
            .changes
            .in_group(group)
            .into_iter()
            .flat_map(|e| paths(group, e))
            .collect();
        let op = if group == Group::Staged {
            ChangeOp::Unstage(p)
        } else {
            ChangeOp::Stage(p)
        };
        self.run_change(op, cx);
    }

    fn folder_paths(&self, group: Group, dir: &str) -> Vec<String> {
        self.changes
            .in_group(group)
            .into_iter()
            .filter(|e| e.path.starts_with(dir))
            .flat_map(|e| paths(group, e))
            .collect()
    }

    pub fn stage_folder(&mut self, group: Group, dir: &str, cx: &mut Context<Self>) {
        let p = self.folder_paths(group, dir);
        if p.is_empty() {
            return;
        }
        let op = if group == Group::Staged {
            ChangeOp::Unstage(p)
        } else {
            ChangeOp::Stage(p)
        };
        self.run_change(op, cx);
    }

    pub fn discard_folder(
        &mut self,
        group: Group,
        dir: &str,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let p = self.folder_paths(group, dir);
        let (files, name) = (format::files(p.len()), dir.trim_end_matches('/'));
        let dialog = match group {
            _ if p.is_empty() => return,
            Group::Untracked => Dialog::Confirm {
                title: format!("Delete {files} in {name}?"),
                body: format!(
                    "Git does not track these files, so discarding deletes {files} in {name} from disk. This cannot be undone."
                ),
                confirm: "Delete files".into(),
                danger: true,
                action: OpAction::Change(ChangeOp::Delete(p)),
            },
            Group::Changes => Dialog::Confirm {
                title: format!("Discard changes in {name}?"),
                body: format!(
                    "Every changed file in {name} goes back to its staged version. The unstaged changes in {files} are lost."
                ),
                confirm: "Discard changes".into(),
                danger: true,
                action: OpAction::Change(ChangeOp::Discard(p)),
            },
            Group::Staged | Group::Conflicts => return,
        };
        self.ask(dialog, window, cx);
    }

    pub fn discard_change(&mut self, key: &RowKey, window: &mut Window, cx: &mut Context<Self>) {
        let Some(e) = self.changes.entry(key).cloned() else {
            return;
        };
        let name = e.path.clone();
        let dialog = match key.group {
            Group::Untracked => Dialog::Confirm {
                title: format!("Delete {name}?"),
                body: format!(
                    "{name} is not tracked by Git, so discarding it deletes the file from disk. This cannot be undone."
                ),
                confirm: "Delete file".into(),
                danger: true,
                action: OpAction::Change(ChangeOp::Delete(vec![name])),
            },
            Group::Changes => Dialog::Confirm {
                title: format!("Discard changes to {name}?"),
                body: format!(
                    "The working tree copy of {name} goes back to the staged version. The unstaged changes are lost."
                ),
                confirm: "Discard changes".into(),
                danger: true,
                action: OpAction::Change(ChangeOp::Discard(vec![name])),
            },
            Group::Staged | Group::Conflicts => return,
        };
        self.ask(dialog, window, cx);
    }

    pub fn commit_message(&self, cx: &gpui::App) -> String {
        let summary = self.changes.summary.read(cx).text().trim().to_string();
        let body = self.changes.body.read(cx).text().trim().to_string();
        if body.is_empty() {
            summary
        } else {
            format!("{summary}\n\n{body}")
        }
    }

    pub fn can_commit(&self, cx: &gpui::App) -> bool {
        !self.busy()
            && self.changes.staged_count() > 0
            && !self.changes.summary.read(cx).text().trim().is_empty()
    }

    pub fn commit_changes(&mut self, cx: &mut Context<Self>) {
        if !self.can_commit(cx) {
            return;
        }
        let text = self.commit_message(cx);
        self.run_change(ChangeOp::Commit(text), cx);
    }

    pub fn clear_commit_message(&mut self, cx: &mut Context<Self>) {
        for field in [self.changes.summary.clone(), self.changes.body.clone()] {
            field.update(cx, |f, cx| f.set_text("", cx));
        }
    }
}
