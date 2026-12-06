use std::path::Path;

use super::ops::{self, PullMode};
use super::workspace_status::RepoStatus;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BatchKind {
    Fetch,
    Pull(PullMode),
    Push,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum RepoResult {
    Done(String),
    Skipped(String),
    Failed(String),
}

impl RepoResult {
    pub fn text(&self) -> &str {
        match self {
            RepoResult::Done(t) | RepoResult::Skipped(t) | RepoResult::Failed(t) => t,
        }
    }
}

pub fn mode_word(mode: PullMode) -> &'static str {
    match mode {
        PullMode::FastForward => "fast-forward",
        PullMode::Rebase => "rebase",
        PullMode::Merge => "merge",
    }
}

fn clean(message: &str) -> String {
    message.split_whitespace().collect::<Vec<_>>().join(" ")
}

fn refusal(message: &str) -> Option<&'static str> {
    let m = message.to_lowercase();
    if m.contains("would be overwritten") || m.contains("uncommitted changes") {
        Some("local changes in the way")
    } else if m.contains("diverged") || m.contains("not possible to fast-forward") {
        Some("diverged: open it to rebase or merge")
    } else {
        None
    }
}

pub fn skip_reason(kind: BatchKind, status: &RepoStatus) -> Option<&'static str> {
    if kind == BatchKind::Fetch {
        return None;
    }
    if status.branch.is_none() {
        return Some("detached");
    }
    if status.upstream_gone {
        return Some("upstream is gone");
    }
    match kind {
        BatchKind::Pull(_) if status.upstream.is_none() => Some("no upstream"),
        BatchKind::Pull(PullMode::FastForward) if status.diverged() => {
            Some("diverged: open it to rebase or merge")
        }
        _ => None,
    }
}

pub fn run(repo: &Path, kind: BatchKind, status: &RepoStatus) -> RepoResult {
    if let Some(reason) = skip_reason(kind, status) {
        return RepoResult::Skipped(reason.into());
    }
    let result = match kind {
        BatchKind::Fetch => ops::fetch_prune(repo).map(|()| "fetched".to_string()),
        BatchKind::Pull(mode) => ops::pull(repo, mode).map(|()| "pulled".to_string()),
        BatchKind::Push => {
            let branch = status.branch.clone().unwrap_or_default();
            ops::push(repo, &branch, status.upstream.is_some()).map(|()| format!("pushed {branch}"))
        }
    };
    match result {
        Ok(text) => RepoResult::Done(text),
        Err(e) => match refusal(&e.message) {
            Some(reason) => RepoResult::Skipped(reason.into()),
            None => RepoResult::Failed(clean(&e.message)),
        },
    }
}
