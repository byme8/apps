use std::path::{Path, PathBuf};

use super::cmd::{self, GitResult};

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Head {
    pub hash: Option<String>,
    pub branch: Option<String>,
}

pub fn discover(path: &Path) -> GitResult<PathBuf> {
    let out = cmd::text(path, &["rev-parse", "--show-toplevel"])?;
    Ok(PathBuf::from(out.trim()))
}

pub fn head(repo: &Path) -> GitResult<Head> {
    let hash = cmd::output_codes(repo, &["rev-parse", "-q", "--verify", "HEAD"], &[0, 1])
        .map(|(code, out)| (code == 0).then(|| cmd::lossy(&out).trim().to_string()))?;
    let branch = cmd::output_codes(repo, &["symbolic-ref", "-q", "--short", "HEAD"], &[0, 1])
        .map(|(code, out)| (code == 0).then(|| cmd::lossy(&out).trim().to_string()))?;
    Ok(Head { hash, branch })
}

pub fn other_worktree_on(repo: &Path, branch: &str) -> GitResult<Option<String>> {
    let here = cmd::text(repo, &["rev-parse", "--show-toplevel"])
        .ok()
        .map(|t| t.trim().to_string());
    let out = cmd::output(repo, &["worktree", "list", "--porcelain", "-z"])?;
    let wanted = format!("branch refs/heads/{branch}");
    let mut path: Option<String> = None;
    for field in out.split(|b| *b == 0).map(cmd::lossy) {
        if let Some(p) = field.strip_prefix("worktree ") {
            path = Some(p.to_string());
        } else if field == wanted
            && let Some(p) = path.as_ref()
            && here.as_deref() != Some(p.as_str())
        {
            return Ok(Some(p.clone()));
        }
    }
    Ok(None)
}
