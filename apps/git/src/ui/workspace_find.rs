use std::path::PathBuf;

use crate::git::workspace::{self, FoundRepo};
use crate::git::{repo, worktree};
use crate::recent;

const MIN_REPOS: usize = 2;

pub enum Found {
    Workspace(PathBuf, Vec<FoundRepo>, Option<PathBuf>),
    Repo(PathBuf),
    Nothing,
}

pub fn find(path: PathBuf, state_dir: Option<PathBuf>, explicit: bool) -> Found {
    let repos = if explicit {
        workspace::scan(&path)
    } else {
        Vec::new()
    };
    if repos.iter().filter(|r| r.opens()).count() >= MIN_REPOS {
        let active = state_dir
            .and_then(|dir| recent::load(&dir).ok())
            .and_then(|l| l.value.into_iter().find(|r| recent::same(&r.path, &path)))
            .and_then(|r| r.active)
            .or_else(|| {
                repos
                    .iter()
                    .find(|r| r.path == path)
                    .map(|r| r.path.clone())
            });
        return Found::Workspace(path, repos, active);
    }
    match repo::discover(&path) {
        Ok(top) => with_worktrees(top),
        Err(_) if repos.len() == 1 && repos[0].opens() => Found::Repo(repos[0].path.clone()),
        Err(_) => Found::Nothing,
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
