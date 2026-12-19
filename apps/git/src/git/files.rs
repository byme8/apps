use std::cmp::Ordering;
use std::collections::HashSet;
use std::fs;
use std::path::Path;

use super::cmd;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FileEntry {
    pub name: String,
    pub rel: String,
    pub is_dir: bool,
    pub ignored: bool,
}

fn child_rel(dir: &str, name: &str) -> String {
    if dir.is_empty() {
        name.to_string()
    } else {
        format!("{dir}/{name}")
    }
}

fn ignored_among(repo: &Path, entries: &[FileEntry]) -> HashSet<String> {
    let input: Vec<u8> = entries
        .iter()
        .flat_map(|e| {
            let suffix = if e.is_dir { "/" } else { "" };
            format!("{}{suffix}\0", e.rel).into_bytes()
        })
        .collect();
    let args = ["check-ignore", "-z", "--stdin"];
    let Ok(out) = cmd::output_with_stdin(repo, &args, &input) else {
        return HashSet::new();
    };
    cmd::split_nul(&out)
        .into_iter()
        .map(|p| cmd::lossy(p).trim_end_matches('/').to_string())
        .collect()
}

fn order(a: &FileEntry, b: &FileEntry) -> Ordering {
    b.is_dir
        .cmp(&a.is_dir)
        .then_with(|| a.name.to_lowercase().cmp(&b.name.to_lowercase()))
}

/// `git_ignores` is false for a folder that is not a repository: nothing is checked with git.
pub fn list_dir(repo: &Path, dir: &str, parent_ignored: bool, git_ignores: bool) -> Vec<FileEntry> {
    let Ok(read) = fs::read_dir(repo.join(dir)) else {
        return Vec::new();
    };
    let mut entries: Vec<FileEntry> = read
        .flatten()
        .filter(|e| e.file_name() != ".git")
        .map(|e| {
            let name = e.file_name().to_string_lossy().into_owned();
            FileEntry {
                rel: child_rel(dir, &name),
                is_dir: e.file_type().is_ok_and(|t| t.is_dir()),
                ignored: parent_ignored,
                name,
            }
        })
        .collect();
    if git_ignores && !parent_ignored && !entries.is_empty() {
        let ignored = ignored_among(repo, &entries);
        for e in &mut entries {
            e.ignored = ignored.contains(&e.rel);
        }
    }
    entries.sort_by(order);
    entries
}
