use std::collections::HashSet;
use std::fs;
use std::path::{Path, PathBuf};

use super::{cmd, worktree};

pub const WORKTREES_LABEL: &str = ".worktrees";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    Repo,
    Worktrees,
    Worktree,
    Folder,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FoundRepo {
    pub path: PathBuf,
    pub label: String,
    pub depth: usize,
    pub has_children: bool,
    pub kind: Kind,
}

impl FoundRepo {
    pub fn opens(&self) -> bool {
        matches!(self.kind, Kind::Repo | Kind::Worktree)
    }

    pub fn is_folder(&self) -> bool {
        self.kind == Kind::Folder
    }
}

pub fn is_repo(dir: &Path) -> bool {
    let git = dir.join(".git");
    git.join("HEAD").is_file() && git.join("objects").is_dir() && git.join("refs").is_dir()
}

fn ignored_dirs(repo: &Path) -> HashSet<PathBuf> {
    let args = [
        "ls-files",
        "--others",
        "--ignored",
        "--exclude-standard",
        "--directory",
        "-z",
    ];
    let Ok(out) = cmd::output(repo, &args) else {
        return HashSet::new();
    };
    cmd::split_nul(&out)
        .into_iter()
        .map(cmd::lossy)
        .filter_map(|p| {
            let dir = p.strip_suffix('/')?;
            Some(
                dir.split('/')
                    .fold(repo.to_path_buf(), |acc, part| acc.join(part)),
            )
        })
        .collect()
}

fn walk(dir: &Path, ignored: &HashSet<PathBuf>, found: &mut Vec<PathBuf>) {
    let own;
    let ignored = if is_repo(dir) {
        found.push(dir.to_path_buf());
        own = ignored_dirs(dir);
        &own
    } else {
        ignored
    };
    let Ok(entries) = fs::read_dir(dir) else {
        return;
    };
    let mut children: Vec<PathBuf> = entries
        .flatten()
        .filter(|e| e.file_type().is_ok_and(|t| t.is_dir()) && e.file_name() != ".git")
        .map(|e| e.path())
        .collect();
    children.sort();
    for child in children {
        if !ignored.contains(&child) || is_repo(&child) {
            walk(&child, ignored, found);
        }
    }
}

fn label(path: &Path, base: &Path) -> String {
    let rel = path.strip_prefix(base).unwrap_or(path);
    if rel.as_os_str().is_empty() {
        return file_name(path);
    }
    rel.components()
        .map(|c| c.as_os_str().to_string_lossy().into_owned())
        .collect::<Vec<_>>()
        .join("/")
}

pub fn tree(root: &Path, repos: &[PathBuf]) -> Vec<FoundRepo> {
    let mut out: Vec<FoundRepo> = Vec::new();
    let mut stack: Vec<(usize, &Path)> = Vec::new();
    for path in repos {
        while stack.last().is_some_and(|(_, p)| !path.starts_with(p)) {
            stack.pop();
        }
        let base = stack.last().map_or(root, |(_, p)| p);
        if let Some(&(parent, _)) = stack.last() {
            out[parent].has_children = true;
        }
        out.push(FoundRepo {
            path: path.clone(),
            label: label(path, base),
            depth: stack.len(),
            has_children: false,
            kind: Kind::Repo,
        });
        stack.push((out.len() - 1, path));
    }
    out
}

fn file_name(path: &Path) -> String {
    path.file_name().map_or_else(
        || path.display().to_string(),
        |n| n.to_string_lossy().into_owned(),
    )
}

pub fn with_worktrees(
    repos: Vec<FoundRepo>,
    linked: impl Fn(&Path) -> Vec<PathBuf>,
) -> Vec<FoundRepo> {
    let mut out = Vec::with_capacity(repos.len());
    for mut repo in repos {
        let mut trees = linked(&repo.path);
        trees.sort_by_key(|p| file_name(p).to_lowercase());
        if trees.is_empty() {
            out.push(repo);
            continue;
        }
        repo.has_children = true;
        let depth = repo.depth;
        let group = FoundRepo {
            path: repo.path.join(WORKTREES_LABEL),
            label: WORKTREES_LABEL.into(),
            depth: depth + 1,
            has_children: true,
            kind: Kind::Worktrees,
        };
        out.push(repo);
        out.push(group);
        out.extend(trees.into_iter().map(|path| FoundRepo {
            label: file_name(&path),
            path,
            depth: depth + 2,
            has_children: false,
            kind: Kind::Worktree,
        }));
    }
    out
}

pub fn scan(root: &Path) -> Vec<FoundRepo> {
    let mut found = Vec::new();
    walk(root, &HashSet::new(), &mut found);
    with_worktrees(tree(root, &found), worktree::linked)
}

pub fn under_folder(root: &Path, repos: Vec<FoundRepo>) -> Vec<FoundRepo> {
    let folder = FoundRepo {
        path: root.to_path_buf(),
        label: file_name(root),
        depth: 0,
        has_children: !repos.is_empty(),
        kind: Kind::Folder,
    };
    let nested = repos.into_iter().map(|mut r| {
        r.depth += 1;
        r
    });
    std::iter::once(folder).chain(nested).collect()
}
