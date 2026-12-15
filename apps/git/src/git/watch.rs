use std::collections::BTreeSet;
use std::path::{Component, Path, PathBuf};

use futures::channel::mpsc::UnboundedSender;
use notify::{EventKind, RecommendedWatcher, RecursiveMode, Watcher};

use super::cmd::{self, GitError, GitResult};
use super::history_scan::git_dir;

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Change {
    None,
    WorkTree,
    GitState,
}

pub fn watch(repo: &Path, tx: UnboundedSender<PathBuf>) -> notify::Result<RecommendedWatcher> {
    let everything = repo.join(".git").join("index");
    let mut watcher = notify::recommended_watcher(move |event: notify::Result<notify::Event>| {
        let Some(event) = event.ok().filter(|e| !e.need_rescan()) else {
            let _ = tx.unbounded_send(everything.clone());
            return;
        };
        if matches!(event.kind, EventKind::Access(_)) {
            return;
        }
        for path in event.paths {
            let _ = tx.unbounded_send(path);
        }
    })?;
    watcher.watch(repo, RecursiveMode::Recursive)?;
    let git_dir = git_dir(repo);
    if !git_dir.starts_with(repo) {
        watcher.watch(&git_dir, RecursiveMode::Recursive)?;
    }
    Ok(watcher)
}

fn git_state(inside: &Path) -> bool {
    let mut parts = inside.components();
    let Some(Component::Normal(first)) = parts.next() else {
        return false;
    };
    let first = first.to_string_lossy();
    let alone = parts.next().is_none();
    first == "refs"
        || inside == Path::new("logs").join("HEAD")
        || (alone
            && (first == "HEAD"
                || first == "index"
                || first == "packed-refs"
                || first.ends_with("_HEAD")))
}

fn relative(repo: &Path, path: &Path) -> Option<String> {
    let rel = path.strip_prefix(repo).ok()?;
    let parts: Vec<String> = rel
        .components()
        .filter_map(|c| match c {
            Component::Normal(p) => Some(p.to_string_lossy().into_owned()),
            _ => None,
        })
        .collect();
    (!parts.is_empty()).then(|| parts.join("/"))
}

pub fn classify(repo: &Path, paths: Vec<PathBuf>) -> GitResult<Change> {
    let mut work = BTreeSet::new();
    let (dot, git_dir) = (repo.join(".git"), git_dir(repo));
    for path in paths {
        let inside = path
            .strip_prefix(&dot)
            .or_else(|_| path.strip_prefix(&git_dir));
        if let Ok(inside) = inside {
            if git_state(inside) {
                return Ok(Change::GitState);
            }
            continue;
        }
        if let Some(rel) = relative(repo, &path) {
            work.insert(rel);
        }
    }
    if work.is_empty() {
        return Ok(Change::None);
    }
    let ignored = ignored(repo, &work)?;
    Ok(if work.len() > ignored.len() {
        Change::WorkTree
    } else {
        Change::None
    })
}

fn ignored(repo: &Path, rels: &BTreeSet<String>) -> GitResult<BTreeSet<String>> {
    let mut input = Vec::new();
    for rel in rels {
        input.extend_from_slice(rel.as_bytes());
        input.push(0);
    }
    let mut c = cmd::command(repo);
    c.args(["check-ignore", "--stdin", "-z"]);
    let out = cmd::output_piped(c, &input)?;
    match out.status.code() {
        Some(0) | Some(1) => Ok(cmd::split_nul(&out.stdout)
            .into_iter()
            .map(cmd::lossy)
            .filter(|p| rels.contains(p))
            .collect()),
        _ => Err(GitError::new(cmd::lossy(&out.stderr).trim())),
    }
}
