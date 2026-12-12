use std::path::Path;

use super::cmd::{self, GitResult};

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct WorkStatus {
    pub staged: u32,
    pub unstaged: u32,
    pub untracked: u32,
    pub conflicted: u32,
}

impl WorkStatus {
    pub fn total(&self) -> u32 {
        self.staged + self.unstaged + self.untracked + self.conflicted
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Entry {
    pub path: String,
    pub old_path: Option<String>,
    pub index: char,
    pub work: char,
    pub conflicted: bool,
    pub untracked: bool,
}

impl Entry {
    pub fn staged(&self) -> bool {
        !self.conflicted && !self.untracked && self.index != '.'
    }

    pub fn unstaged(&self) -> bool {
        !self.conflicted && !self.untracked && self.work != '.'
    }
}

pub fn raw(repo: &Path) -> GitResult<Vec<u8>> {
    cmd::output(
        repo,
        &[
            "status",
            "--porcelain=v2",
            "--branch",
            "--no-ahead-behind",
            "-z",
            "--untracked-files=all",
        ],
    )
}

pub fn counts(entries: &[Entry]) -> WorkStatus {
    let mut status = WorkStatus::default();
    for e in entries {
        if e.untracked {
            status.untracked += 1;
        } else if e.conflicted {
            status.conflicted += 1;
        } else {
            status.staged += u32::from(e.staged());
            status.unstaged += u32::from(e.unstaged());
        }
    }
    status
}

fn path_after(record: &[u8], fields: usize) -> String {
    let mut rest = record;
    for _ in 0..fields {
        match rest.iter().position(|b| *b == b' ') {
            Some(at) => rest = &rest[at + 1..],
            None => return String::new(),
        }
    }
    cmd::lossy(rest)
}

fn entry(path: String, xy: &[u8], conflicted: bool, untracked: bool) -> Entry {
    let state = |i: usize| xy.get(i).map_or('.', |c| char::from(*c));
    Entry {
        path,
        old_path: None,
        index: state(0),
        work: state(1),
        conflicted,
        untracked,
    }
}

pub fn parse(bytes: &[u8]) -> Vec<Entry> {
    let mut entries = Vec::new();
    let mut records = cmd::split_nul(bytes).into_iter();
    while let Some(record) = records.next() {
        let xy = record.get(2..4).unwrap_or_default();
        match record.first() {
            Some(b'?') => entries.push(entry(path_after(record, 1), b"??", false, true)),
            Some(b'u') => entries.push(entry(path_after(record, 10), xy, true, false)),
            Some(b'1') => entries.push(entry(path_after(record, 8), xy, false, false)),
            Some(b'2') => {
                let mut e = entry(path_after(record, 9), xy, false, false);
                e.old_path = records.next().map(cmd::lossy);
                entries.push(e);
            }
            _ => {}
        }
    }
    entries
}
