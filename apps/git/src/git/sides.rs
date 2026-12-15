use std::collections::HashSet;
use std::path::Path;

use super::cmd::{self, GitResult};

pub fn left_only(repo: &Path, a: &str, b: &str) -> GitResult<HashSet<String>> {
    let range = format!("{a}...{b}");
    let out = cmd::text(
        repo,
        &["rev-list", "--left-only", "--end-of-options", &range, "--"],
    )?;
    Ok(out
        .lines()
        .map(str::trim)
        .filter(|l| !l.is_empty())
        .map(str::to_string)
        .collect())
}
