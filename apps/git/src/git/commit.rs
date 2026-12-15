use std::path::Path;

use super::changes::{FileChange, parse_name_status};
use super::cmd::{self, GitResult};

#[derive(Debug, Clone)]
pub struct CommitDetails {
    pub hash: String,
    pub parents: Vec<String>,
    pub author: String,
    pub author_email: String,
    pub author_time: i64,
    pub committer: String,
    pub committer_email: String,
    pub committer_time: i64,
    pub message: String,
    pub files: Vec<FileChange>,
}

const FORMAT: &str = "--format=%H%x1f%P%x1f%an%x1f%ae%x1f%at%x1f%cn%x1f%ce%x1f%ct%x1f%B";

pub fn commit_files(repo: &Path, hash: &str, parent: Option<&str>) -> GitResult<Vec<FileChange>> {
    let out = match parent {
        Some(p) => cmd::output(
            repo,
            &[
                "diff",
                "--no-ext-diff",
                "--name-status",
                "-z",
                "-M",
                "--end-of-options",
                p,
                hash,
                "--",
            ],
        )?,
        None => cmd::output(
            repo,
            &[
                "diff-tree",
                "--root",
                "-r",
                "--no-commit-id",
                "--name-status",
                "-z",
                "-M",
                "--end-of-options",
                hash,
            ],
        )?,
    };
    Ok(parse_name_status(&out))
}

pub fn details(repo: &Path, rev: &str) -> GitResult<CommitDetails> {
    let text = cmd::text(
        repo,
        &[
            "log",
            "-1",
            "--no-ext-diff",
            FORMAT,
            "--end-of-options",
            rev,
            "--",
        ],
    )?;
    let mut f = text.splitn(9, '\x1f');
    let mut next = || f.next().unwrap_or("").to_string();
    let hash = next();
    let parents: Vec<String> = next()
        .split(' ')
        .filter(|p| !p.is_empty())
        .map(str::to_string)
        .collect();
    let author = next();
    let author_email = next();
    let author_time = next().parse().unwrap_or(0);
    let committer = next();
    let committer_email = next();
    let committer_time = next().parse().unwrap_or(0);
    let message = next().trim_end().to_string();
    let files = commit_files(repo, &hash, parents.first().map(String::as_str))?;
    Ok(CommitDetails {
        hash,
        parents,
        author,
        author_email,
        author_time,
        committer,
        committer_email,
        committer_time,
        message,
        files,
    })
}
