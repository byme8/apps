use std::path::{Path, PathBuf};

use super::cmd::{self, GitResult};

#[derive(Debug, Clone, Default)]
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
