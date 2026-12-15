use std::path::{Path, PathBuf};

use super::cmd;

fn native(path: &str) -> PathBuf {
    Path::new(path).components().collect()
}

pub fn parse_linked(porcelain: &[u8]) -> Vec<PathBuf> {
    let mut records: Vec<Vec<String>> = vec![Vec::new()];
    for field in porcelain.split(|b| *b == 0).map(cmd::lossy) {
        match (field.is_empty(), records.last_mut()) {
            (true, Some(last)) if !last.is_empty() => records.push(Vec::new()),
            (false, Some(last)) => last.push(field),
            _ => {}
        }
    }
    records
        .into_iter()
        .filter(|r| !r.is_empty())
        .skip(1)
        .filter(|r| !r.iter().any(|f| f == "bare" || f.starts_with("prunable")))
        .filter_map(|r| {
            r.iter()
                .find_map(|f| f.strip_prefix("worktree ").map(native))
        })
        .collect()
}

pub fn parse_main(porcelain: &[u8]) -> Option<PathBuf> {
    let mut fields = porcelain.split(|b| *b == 0).map(cmd::lossy);
    let path = fields.next()?.strip_prefix("worktree ").map(native)?;
    let bare = fields.take_while(|f| !f.is_empty()).any(|f| f == "bare");
    (!bare).then_some(path)
}

pub fn main(repo: &Path) -> Option<PathBuf> {
    let out = cmd::output(repo, &["worktree", "list", "--porcelain", "-z"]).ok()?;
    parse_main(&out)
}

pub fn linked(repo: &Path) -> Vec<PathBuf> {
    cmd::output(repo, &["worktree", "list", "--porcelain", "-z"])
        .map(|out| parse_linked(&out))
        .unwrap_or_default()
        .into_iter()
        .filter(|p| p.is_dir())
        .collect()
}
