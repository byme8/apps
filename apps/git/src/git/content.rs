use std::path::Path;

use super::cmd::{self, GitResult};

pub const MAX_BYTES: u64 = 5 * 1024 * 1024;

#[derive(Debug, Clone)]
pub struct FileContent {
    pub bytes: Vec<u8>,
    pub binary: bool,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Encoding {
    Utf8,
    Utf16Le,
    Utf16Be,
}

fn bom(bytes: &[u8]) -> Option<(Encoding, usize)> {
    match bytes {
        [0xEF, 0xBB, 0xBF, ..] => Some((Encoding::Utf8, 3)),
        [0xFF, 0xFE, ..] => Some((Encoding::Utf16Le, 2)),
        [0xFE, 0xFF, ..] => Some((Encoding::Utf16Be, 2)),
        _ => None,
    }
}

fn decode_utf16(bytes: &[u8], big_endian: bool) -> String {
    let units = bytes.as_chunks::<2>().0.iter().map(|p| {
        if big_endian {
            u16::from_be_bytes(*p)
        } else {
            u16::from_le_bytes(*p)
        }
    });
    char::decode_utf16(units)
        .map(|r| r.unwrap_or('\u{FFFD}'))
        .collect()
}

pub fn is_binary(bytes: &[u8]) -> bool {
    if matches!(bom(bytes), Some((Encoding::Utf16Le | Encoding::Utf16Be, _))) {
        return false;
    }
    bytes[..bytes.len().min(8000)].contains(&0)
}

impl FileContent {
    pub fn text(&self) -> Option<String> {
        if self.binary {
            return None;
        }
        Some(match bom(&self.bytes) {
            Some((Encoding::Utf16Le, n)) => decode_utf16(&self.bytes[n..], false),
            Some((Encoding::Utf16Be, n)) => decode_utf16(&self.bytes[n..], true),
            Some((Encoding::Utf8, n)) => String::from_utf8_lossy(&self.bytes[n..]).into_owned(),
            None => String::from_utf8_lossy(&self.bytes).into_owned(),
        })
    }
}

pub fn wrap(bytes: Vec<u8>) -> FileContent {
    let binary = is_binary(&bytes);
    FileContent { bytes, binary }
}

pub fn file_at(repo: &Path, rev: &str, path: &str) -> GitResult<FileContent> {
    let spec = format!("{rev}:{path}");
    cmd::output(repo, &["show", "--end-of-options", &spec]).map(wrap)
}

pub fn blob(repo: &Path, id: &str) -> GitResult<FileContent> {
    cmd::output(repo, &["cat-file", "blob", "--end-of-options", id]).map(wrap)
}

pub fn file_exists_at(repo: &Path, rev: &str, path: &str) -> bool {
    let spec = format!("{rev}:{path}");
    cmd::output_codes(repo, &["cat-file", "-e", "--end-of-options", &spec], &[0]).is_ok()
}

fn parse_size(out: &str) -> GitResult<u64> {
    out.trim()
        .parse()
        .map_err(|_| cmd::GitError::new(format!("unexpected object size: {}", out.trim())))
}

pub fn size_at(repo: &Path, rev: &str, path: &str) -> GitResult<u64> {
    let spec = format!("{rev}:{path}");
    parse_size(&cmd::text(
        repo,
        &["cat-file", "-s", "--end-of-options", &spec],
    )?)
}

pub fn blob_size(repo: &Path, id: &str) -> GitResult<u64> {
    parse_size(&cmd::text(
        repo,
        &["cat-file", "-s", "--end-of-options", id],
    )?)
}

pub fn index_file(repo: &Path, path: &str) -> GitResult<FileContent> {
    file_at(repo, "", path)
}

pub fn index_exists(repo: &Path, path: &str) -> bool {
    file_exists_at(repo, "", path)
}

pub fn index_size(repo: &Path, path: &str) -> GitResult<u64> {
    size_at(repo, "", path)
}

pub fn worktree_file(repo: &Path, path: &str) -> GitResult<FileContent> {
    std::fs::read(repo.join(path))
        .map(wrap)
        .map_err(|e| cmd::GitError::new(e.to_string()))
}

pub fn unstaged(repo: &Path, path: &str) -> GitResult<bool> {
    cmd::output_codes(repo, &["diff", "--quiet", "--", path], &[0, 1]).map(|(code, _)| code == 1)
}

pub fn worktree_size(repo: &Path, path: &str) -> Option<u64> {
    std::fs::metadata(repo.join(path))
        .ok()
        .filter(|m| m.is_file())
        .map(|m| m.len())
}

#[cfg(test)]
#[path = "content_tests.rs"]
mod tests;
