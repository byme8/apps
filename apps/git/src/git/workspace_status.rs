use std::path::{Path, PathBuf};

use super::cmd::{self, GitResult};

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct RepoStatus {
    pub branch: Option<String>,
    pub upstream: Option<String>,
    pub changes: usize,
    pub ahead: u32,
    pub behind: u32,
    pub upstream_gone: bool,
    pub added: u64,
    pub removed: u64,
    pub files: Vec<StatusFile>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct StatusFile {
    pub letter: char,
    pub path: String,
}

impl RepoStatus {
    pub fn diverged(&self) -> bool {
        self.ahead > 0 && self.behind > 0
    }

    pub fn tracks(&self) -> bool {
        self.upstream.is_some() && !self.upstream_gone && self.branch.is_some()
    }
}

fn change_letter(code: char) -> char {
    match code {
        'C' => 'A',
        c @ ('A' | 'M' | 'D' | 'R' | 'T') => c,
        _ => 'M',
    }
}

fn file_entry(line: &str) -> Option<StatusFile> {
    let (fields, letter) = match line.chars().next()? {
        '1' | '2' => {
            let xy: Vec<char> = line.get(2..4)?.chars().collect();
            let code = if xy.get(1) != Some(&'.') {
                xy[1]
            } else {
                xy[0]
            };
            let fields = if line.starts_with('1') { 9 } else { 10 };
            (fields, change_letter(code))
        }
        'u' => (11, '!'),
        '?' => (2, 'U'),
        _ => return None,
    };
    let path = line.splitn(fields, ' ').nth(fields - 1)?.to_string();
    Some(StatusFile { letter, path })
}

pub fn parse_shortstat(text: &str) -> (u64, u64) {
    let mut counts = (0, 0);
    for part in text.split(',').map(str::trim) {
        let Some((n, what)) = part.split_once(' ') else {
            continue;
        };
        let n = n.parse().unwrap_or(0);
        if what.starts_with("insertion") {
            counts.0 = n;
        } else if what.starts_with("deletion") {
            counts.1 = n;
        }
    }
    counts
}

fn line_counts(repo: &Path) -> (u64, u64) {
    let against_head = cmd::text(repo, &["diff", "HEAD", "--shortstat"]);
    against_head
        .or_else(|_| cmd::text(repo, &["diff", "--shortstat"]))
        .map(|t| parse_shortstat(&t))
        .unwrap_or_default()
}

fn parse(out: &[u8]) -> RepoStatus {
    let mut s = RepoStatus::default();
    let mut skip_next = false;
    let mut counts_seen = false;
    for record in cmd::split_nul(out) {
        if skip_next {
            skip_next = false;
            continue;
        }
        let line = cmd::lossy(record);
        if let Some(head) = line.strip_prefix("# branch.head ") {
            s.branch = (head != "(detached)").then(|| head.to_string());
        } else if let Some(up) = line.strip_prefix("# branch.upstream ") {
            s.upstream = Some(up.to_string());
        } else if let Some(ab) = line.strip_prefix("# branch.ab ") {
            counts_seen = true;
            for part in ab.split(' ') {
                if let Some(n) = part.strip_prefix('+') {
                    s.ahead = n.parse().unwrap_or(0);
                } else if let Some(n) = part.strip_prefix('-') {
                    s.behind = n.parse().unwrap_or(0);
                }
            }
        } else if !line.starts_with('#') && !line.is_empty() {
            s.changes += 1;
            s.files.extend(file_entry(&line));
            skip_next = line.starts_with("2 ");
        }
    }
    s.upstream_gone = s.upstream.is_some() && !counts_seen;
    s
}

pub fn read(repo: &Path) -> GitResult<RepoStatus> {
    let args = [
        "status",
        "--porcelain=v2",
        "--branch",
        "-z",
        "--untracked-files=all",
    ];
    let mut status = parse(&cmd::output(repo, &args)?);
    if status.changes > 0 {
        (status.added, status.removed) = line_counts(repo);
    }
    Ok(status)
}

const PARALLEL: usize = 8;

pub fn read_all(repos: &[PathBuf]) -> Vec<(PathBuf, RepoStatus)> {
    repos
        .chunks(PARALLEL)
        .flat_map(|chunk| {
            std::thread::scope(|scope| {
                let jobs: Vec<_> = chunk
                    .iter()
                    .map(|r| scope.spawn(move || (r.clone(), read(r))))
                    .collect();
                jobs.into_iter()
                    .filter_map(|j| j.join().ok())
                    .filter_map(|(path, status)| status.ok().map(|s| (path, s)))
                    .collect::<Vec<_>>()
            })
        })
        .collect()
}
