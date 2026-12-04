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
    cmd::output(repo, &args).map(|out| parse(&out))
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
