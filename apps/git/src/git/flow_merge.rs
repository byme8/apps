use std::path::Path;

use super::cmd::{self, GitError, GitResult};
use super::flow_plan::{commit_merge, is_ancestor, merge_message, merge_tree};
use super::merge;
use super::repo;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Merged {
    UpToDate,
    FastForward,
    MergeCommit,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum StopReason {
    Conflicts(Vec<String>),
    Failed(String),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Stop {
    pub index: usize,
    pub from: String,
    pub to: String,
    pub reason: StopReason,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Report {
    pub merged: Vec<(String, String, Merged)>,
    pub stopped: Option<Stop>,
}

fn oid(repo: &Path, branch: &str) -> GitResult<String> {
    let spec = format!("refs/heads/{branch}^{{commit}}");
    Ok(
        cmd::text(repo, &["rev-parse", "--verify", "--end-of-options", &spec])?
            .trim()
            .to_string(),
    )
}

fn update_ref(repo: &Path, branch: &str, new: &str, old: &str, reason: &str) -> GitResult<()> {
    let full = format!("refs/heads/{branch}");
    cmd::output(repo, &["update-ref", "-m", reason, &full, new, old]).map(|_| ())
}

fn conflicts(repo: &Path, to: &str, from: &str) -> Result<(), StopReason> {
    let found = merge::predict(repo, to, from).map_err(|e| StopReason::Failed(e.message))?;
    if found.conflicts.is_empty() {
        return Ok(());
    }
    let mut paths: Vec<String> = found.conflicts.into_iter().map(|c| c.path).collect();
    paths.dedup();
    Err(StopReason::Conflicts(paths))
}

fn in_worktree(repo: &Path, from: &str, to: &str, ff: bool) -> Result<Merged, StopReason> {
    let failed = |e: GitError| StopReason::Failed(e.message);
    let full = format!("refs/heads/{from}");
    let message = merge_message(from, to);
    cmd::output(
        repo,
        &[
            "merge",
            "--ff",
            "--no-edit",
            "-m",
            &message,
            "--end-of-options",
            &full,
        ],
    )
    .map_err(failed)?;
    Ok(if ff {
        Merged::FastForward
    } else {
        Merged::MergeCommit
    })
}

fn elsewhere(branch: &str, path: &str) -> String {
    format!(
        "{branch} is checked out in another worktree ({path}); merge there or switch that worktree away from it"
    )
}

pub fn merge_step(repo: &Path, from: &str, to: &str) -> Result<Merged, StopReason> {
    let failed = |e: GitError| StopReason::Failed(e.message);
    let from_oid = oid(repo, from).map_err(failed)?;
    let to_oid = oid(repo, to).map_err(failed)?;
    if is_ancestor(repo, &from_oid, &to_oid).map_err(failed)? {
        return Ok(Merged::UpToDate);
    }
    let ff = is_ancestor(repo, &to_oid, &from_oid).map_err(failed)?;
    let checked_out = repo::head(repo).map_err(failed)?.branch.as_deref() == Some(to);
    if !checked_out && let Some(path) = repo::other_worktree_on(repo, to).map_err(failed)? {
        return Err(StopReason::Failed(elsewhere(to, &path)));
    }
    if !ff {
        conflicts(repo, &to_oid, &from_oid)?;
    }
    if checked_out {
        return in_worktree(repo, from, to, ff);
    }
    let reason = format!("branch flow: merge {from} into {to}");
    if ff {
        update_ref(repo, to, &from_oid, &to_oid, &reason).map_err(failed)?;
        return Ok(Merged::FastForward);
    }
    let tree = merge_tree(repo, &to_oid, &from_oid)
        .map_err(failed)?
        .ok_or_else(|| StopReason::Conflicts(Vec::new()))?;
    let commit =
        commit_merge(repo, &tree, &to_oid, &from_oid, &merge_message(from, to)).map_err(failed)?;
    update_ref(repo, to, &commit, &to_oid, &reason).map_err(failed)?;
    Ok(Merged::MergeCommit)
}

pub fn run(repo: &Path, pairs: &[(String, String)]) -> Report {
    let mut report = Report::default();
    for (index, (from, to)) in pairs.iter().enumerate() {
        match merge_step(repo, from, to) {
            Ok(kind) => report.merged.push((from.clone(), to.clone(), kind)),
            Err(reason) => {
                report.stopped = Some(Stop {
                    index,
                    from: from.clone(),
                    to: to.clone(),
                    reason,
                });
                break;
            }
        }
    }
    report
}
