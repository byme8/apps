use std::path::Path;

use super::cmd::{self, GitResult};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RefKind {
    Local,
    Remote,
    Tag,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RefInfo {
    pub name: String,
    pub full: String,
    pub hash: String,
    pub kind: RefKind,
    pub upstream: Option<String>,
    pub ahead: u32,
    pub behind: u32,
    pub upstream_gone: bool,
    pub is_head: bool,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Refs {
    pub locals: Vec<RefInfo>,
    pub remotes: Vec<RefInfo>,
    pub tags: Vec<RefInfo>,
}

const FORMAT: &str = "--format=%(refname)%1f%(objectname)%1f%(*objectname)%1f%(upstream:short)%1f%(upstream:track,nobracket)%1f%(HEAD)%1f%(creatordate:unix)%00";

fn parse_track(track: &str) -> (u32, u32, bool) {
    if track == "gone" {
        return (0, 0, true);
    }
    let (mut ahead, mut behind) = (0, 0);
    for part in track.split(", ") {
        if let Some(n) = part.strip_prefix("ahead ") {
            ahead = n.parse().unwrap_or(0);
        } else if let Some(n) = part.strip_prefix("behind ") {
            behind = n.parse().unwrap_or(0);
        }
    }
    (ahead, behind, false)
}

fn parse_ref(record: &str) -> Option<RefInfo> {
    let f: Vec<&str> = record.trim_start_matches('\n').split('\x1f').collect();
    if f.len() < 7 {
        return None;
    }
    let full = f[0];
    let (kind, name) = if let Some(n) = full.strip_prefix("refs/heads/") {
        (RefKind::Local, n)
    } else if let Some(n) = full.strip_prefix("refs/remotes/") {
        if n.ends_with("/HEAD") {
            return None;
        }
        (RefKind::Remote, n)
    } else {
        (RefKind::Tag, full.strip_prefix("refs/tags/")?)
    };
    let (ahead, behind, upstream_gone) = parse_track(f[4]);
    Some(RefInfo {
        name: name.to_string(),
        full: full.to_string(),
        hash: f[1].to_string(),
        kind,
        upstream: (!f[3].is_empty()).then(|| f[3].to_string()),
        ahead,
        behind,
        upstream_gone,
        is_head: f[5] == "*",
    })
}

pub fn list(repo: &Path) -> GitResult<Refs> {
    let out = cmd::output(
        repo,
        &[
            "for-each-ref",
            FORMAT,
            "refs/heads",
            "refs/remotes",
            "refs/tags",
        ],
    )?;
    let mut refs = Refs::default();
    for record in cmd::split_nul(&out) {
        let Some(info) = parse_ref(&String::from_utf8_lossy(record)) else {
            continue;
        };
        match info.kind {
            RefKind::Local => refs.locals.push(info),
            RefKind::Remote => refs.remotes.push(info),
            RefKind::Tag => refs.tags.push(info),
        }
    }
    Ok(refs)
}

#[cfg(test)]
#[path = "refs_tests.rs"]
mod tests;
