use std::collections::HashSet;
use std::fs;
use std::path::{Path, PathBuf};

use super::cmd;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FoundRepo {
    pub path: PathBuf,
    pub label: String,
    pub depth: usize,
    pub has_children: bool,
}

fn is_repo(dir: &Path) -> bool {
    dir.join(".git").exists()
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
        return path.file_name().map_or_else(
            || path.display().to_string(),
            |n| n.to_string_lossy().into_owned(),
        );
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
        });
        stack.push((out.len() - 1, path));
    }
    out
}

pub fn scan(root: &Path) -> Vec<FoundRepo> {
    let mut found = Vec::new();
    walk(root, &HashSet::new(), &mut found);
    tree(root, &found)
}
