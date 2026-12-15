use std::path::Path;

use super::cmd::{self, GitResult};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DiffMode {
    SinceMergeBase,
    Now,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FileChange {
    pub status: char,
    pub score: u32,
    pub path: String,
    pub old_path: Option<String>,
}

pub fn range(a: &str, b: &str, mode: DiffMode) -> String {
    match mode {
        DiffMode::SinceMergeBase => format!("{a}...{b}"),
        DiffMode::Now => format!("{a}..{b}"),
    }
}

pub fn parse_name_status(out: &[u8]) -> Vec<FileChange> {
    let tokens = cmd::split_nul(out);
    let mut files = Vec::new();
    let mut i = 0;
    while i < tokens.len() {
        let status = cmd::lossy(tokens[i]);
        let Some(letter) = status.trim().chars().next() else {
            i += 1;
            continue;
        };
        let score = status.trim()[1..].parse().unwrap_or(0);
        if matches!(letter, 'R' | 'C') {
            if i + 2 >= tokens.len() {
                break;
            }
            files.push(FileChange {
                status: letter,
                score,
                old_path: Some(cmd::lossy(tokens[i + 1])),
                path: cmd::lossy(tokens[i + 2]),
            });
            i += 3;
        } else {
            if i + 1 >= tokens.len() {
                break;
            }
            files.push(FileChange {
                status: letter,
                score,
                path: cmd::lossy(tokens[i + 1]),
                old_path: None,
            });
            i += 2;
        }
    }
    files
}

pub fn changed_files(repo: &Path, a: &str, b: &str, mode: DiffMode) -> GitResult<Vec<FileChange>> {
    let range = range(a, b, mode);
    let out = cmd::output(
        repo,
        &[
            "diff",
            "--no-ext-diff",
            "--name-status",
            "-z",
            "-M",
            "--end-of-options",
            &range,
            "--",
        ],
    )?;
    Ok(parse_name_status(&out))
}

#[cfg(test)]
#[path = "changes_tests.rs"]
mod tests;
