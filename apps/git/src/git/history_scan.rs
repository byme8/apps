use std::collections::BTreeMap;
use std::path::{Component, Path, PathBuf};
use std::time::SystemTime;

use super::cmd::{self, GitError, GitResult};
use super::status;

#[derive(Clone, Default)]
pub struct Listed {
    pub head_blob: Option<String>,
    pub disk_blob: Option<String>,
    pub added: bool,
    pub untracked: bool,
    pub conflicted: bool,
}

#[derive(Clone, Default)]
pub struct Scan {
    pub head: Option<String>,
    pub branch: Option<String>,
    pub at: Option<SystemTime>,
    pub listed: BTreeMap<String, Listed>,
}

impl Scan {
    pub fn conflicted(&self) -> bool {
        self.listed.values().any(|l| l.conflicted)
    }
}

pub fn read(repo: &Path) -> GitResult<Scan> {
    let at = SystemTime::now();
    parse(&status::raw(repo)?, at)
}

fn plain(path: &Path) -> PathBuf {
    let mut out = PathBuf::new();
    for part in path.components() {
        match part {
            Component::CurDir => {}
            Component::ParentDir => {
                out.pop();
            }
            part => out.push(part),
        }
    }
    out
}

pub fn git_dir(repo: &Path) -> PathBuf {
    let dot = repo.join(".git");
    let linked = std::fs::read_to_string(&dot).ok().and_then(|text| {
        let dir = text.strip_prefix("gitdir:")?.trim().to_string();
        Some(plain(&repo.join(dir)))
    });
    linked.unwrap_or(dot)
}

pub fn common_dir(repo: &Path) -> PathBuf {
    let dir = git_dir(repo);
    match std::fs::read_to_string(dir.join("commondir")) {
        Ok(common) => plain(&dir.join(common.trim())),
        Err(_) => dir,
    }
}

pub fn present(id: &str) -> Option<String> {
    (!id.is_empty() && id.bytes().any(|b| b != b'0')).then(|| id.to_string())
}

pub fn recorded_mode(mode: &str) -> bool {
    !matches!(mode, "160000" | "120000" | "040000")
}

pub fn parse(bytes: &[u8], at: SystemTime) -> GitResult<Scan> {
    let mut scan = Scan {
        at: Some(at),
        ..Scan::default()
    };
    let mut oid = None;
    let mut records = cmd::split_nul(bytes).into_iter().map(cmd::lossy);
    while let Some(record) = records.next() {
        if let Some(id) = record.strip_prefix("# branch.oid ") {
            oid = Some(id.to_string());
        } else if let Some(name) = record.strip_prefix("# branch.head ") {
            if name == "(unknown)" {
                return Err(GitError::new("the current branch cannot be read"));
            }
            scan.branch = (name != "(detached)").then(|| name.to_string());
        } else if let Some(path) = record.strip_prefix("? ") {
            if !path.ends_with('/') {
                scan.listed.entry(path.to_string()).or_default().untracked = true;
            }
        } else if let Some(rest) = record.strip_prefix("1 ") {
            ordinary(&mut scan, rest);
        } else if let Some(rest) = record.strip_prefix("2 ") {
            renamed(&mut scan, rest, records.next());
        } else if let Some(rest) = record.strip_prefix("u ") {
            let fields: Vec<&str> = rest.splitn(10, ' ').collect();
            if let [_, sub, .., path] = fields.as_slice()
                && !sub.starts_with('S')
            {
                let l = scan.listed.entry(path.to_string()).or_default();
                l.conflicted = true;
            }
        }
    }
    let oid = oid.ok_or_else(|| GitError::new("git status did not report HEAD"))?;
    scan.head = (oid != "(initial)").then_some(oid);
    Ok(scan)
}

fn links(modes: &[&str]) -> bool {
    modes.iter().any(|m| !recorded_mode(m))
}

fn ordinary(scan: &mut Scan, rest: &str) {
    let fields: Vec<&str> = rest.splitn(8, ' ').collect();
    let [xy, sub, mh, mi, mw, hh, hi, path] = fields.as_slice() else {
        return;
    };
    if sub.starts_with('S') || links(&[mh, mi, mw]) {
        return;
    }
    let l = scan.listed.entry(path.to_string()).or_default();
    l.head_blob = present(hh);
    l.added = xy.starts_with('A');
    l.disk_blob = present(hi).filter(|_| xy.ends_with('.') && !xy.starts_with('D'));
}

fn renamed(scan: &mut Scan, rest: &str, old: Option<String>) {
    let fields: Vec<&str> = rest.splitn(9, ' ').collect();
    let [xy, sub, mh, mi, mw, hh, hi, score, path] = fields.as_slice() else {
        return;
    };
    if sub.starts_with('S') || links(&[mh, mi, mw]) {
        return;
    }
    let l = scan.listed.entry(path.to_string()).or_default();
    l.disk_blob = present(hi).filter(|_| xy.ends_with('.'));
    if let Some(old) = old.filter(|_| score.starts_with('R')) {
        scan.listed.entry(old).or_default().head_blob = present(hh);
    }
}
