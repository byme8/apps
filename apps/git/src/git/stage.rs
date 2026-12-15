use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

use super::cmd::{self, GitError, GitResult};

const ARGV_BUDGET: usize = 16 * 1024;

fn run_on(repo: &Path, args: &[&str], paths: &[String]) -> GitResult<()> {
    if paths.is_empty() {
        return Ok(());
    }
    let mut all = vec!["--literal-pathspecs"];
    all.extend_from_slice(args);
    all.extend(["--pathspec-from-file=-", "--pathspec-file-nul"]);
    let mut input = Vec::new();
    for p in paths {
        input.extend_from_slice(p.as_bytes());
        input.push(0);
    }
    cmd::output_with_stdin(repo, &all, &input).map(|_| ())
}

fn run_on_argv(repo: &Path, args: &[&str], paths: &[String]) -> GitResult<()> {
    let mut rest = paths;
    while !rest.is_empty() {
        let mut len = 0;
        let take = rest
            .iter()
            .take_while(|p| {
                len += p.len() + 3;
                len <= ARGV_BUDGET
            })
            .count()
            .max(1);
        let mut all = vec!["--literal-pathspecs"];
        all.extend_from_slice(args);
        all.push("--");
        all.extend(rest[..take].iter().map(String::as_str));
        cmd::output(repo, &all)?;
        rest = &rest[take..];
    }
    Ok(())
}

pub fn has_head(repo: &Path) -> bool {
    cmd::output(repo, &["rev-parse", "-q", "--verify", "HEAD"]).is_ok()
}

pub fn stage(repo: &Path, paths: &[String]) -> GitResult<()> {
    run_on(repo, &["add", "-A"], paths)
}

pub fn unstage(repo: &Path, paths: &[String]) -> GitResult<()> {
    if has_head(repo) {
        run_on(repo, &["restore", "--staged"], paths)
    } else {
        run_on(repo, &["rm", "--cached", "-r", "-q"], paths)
    }
}

pub fn discard(repo: &Path, paths: &[String]) -> GitResult<()> {
    run_on(repo, &["restore", "--worktree"], paths)
}

pub fn delete_untracked(repo: &Path, paths: &[String]) -> GitResult<()> {
    run_on_argv(repo, &["clean", "-f", "-q"], paths)
}

pub fn message_file() -> PathBuf {
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |d| d.as_nanos());
    std::env::temp_dir().join(format!(
        "nobs-git-commit-{}-{nanos}.txt",
        std::process::id()
    ))
}

pub fn commit(repo: &Path, message: &str) -> GitResult<()> {
    commit_with(repo, message, &message_file())
}

pub fn commit_with(repo: &Path, message: &str, file: &Path) -> GitResult<()> {
    std::fs::write(file, message)
        .map_err(|e| GitError::new(format!("cannot write the commit message: {e}")))?;
    let path = file.to_string_lossy().into_owned();
    let result = cmd::output(repo, &["commit", "-q", "--cleanup=whitespace", "-F", &path]);
    let _ = std::fs::remove_file(file);
    result.map(|_| ())
}
