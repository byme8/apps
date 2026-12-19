use std::path::{Path, PathBuf};

use crate::git::workspace::{self, FoundRepo};
use crate::git::{repo, worktree};
use crate::recent;

const MIN_REPOS: usize = 2;

pub enum Found {
    Workspace(PathBuf, Vec<FoundRepo>, Option<PathBuf>),
    Repo(PathBuf),
    /// Nothing to open, and why, for an explicit open.
    Nothing(String),
}

fn remembered(state_dir: Option<PathBuf>, path: &Path) -> Option<PathBuf> {
    state_dir
        .and_then(|dir| recent::load(&dir).ok())
        .and_then(|l| l.value.into_iter().find(|r| recent::same(&r.path, path)))
        .and_then(|r| r.active)
}

pub fn find(path: PathBuf, state_dir: Option<PathBuf>, explicit: bool) -> Found {
    let repos = if explicit {
        workspace::scan(&path)
    } else {
        Vec::new()
    };
    let inside = repo::discover(&path);
    if explicit && inside.is_err() && path.is_dir() && !workspace::is_repo(&path) {
        let known =
            |a: &PathBuf| recent::same(a, &path) || repos.iter().any(|r| recent::same(&r.path, a));
        let active = remembered(state_dir, &path)
            .filter(known)
            .or_else(|| Some(path.clone()));
        let repos = workspace::under_folder(&path, repos);
        return Found::Workspace(path, repos, active);
    }
    if repos.iter().filter(|r| r.opens()).count() >= MIN_REPOS {
        let active = remembered(state_dir, &path).or_else(|| {
            repos
                .iter()
                .find(|r| r.path == path)
                .map(|r| r.path.clone())
        });
        return Found::Workspace(path, repos, active);
    }
    match inside {
        Ok(top) => with_worktrees(top),
        Err(e) if workspace::is_repo(&path) => Found::Nothing(format!("{}: {e}", path.display())),
        Err(_) => Found::Nothing(format!("{} is not a folder.", path.display())),
    }
}

fn with_worktrees(top: PathBuf) -> Found {
    let main = worktree::main(&top).unwrap_or_else(|| top.clone());
    let tree = workspace::tree(&main, std::slice::from_ref(&main));
    let repos = workspace::with_worktrees(tree, worktree::linked);
    if repos.len() > 1 {
        Found::Workspace(main, repos, Some(top))
    } else {
        Found::Repo(top)
    }
}
