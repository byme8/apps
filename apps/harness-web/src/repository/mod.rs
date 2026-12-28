mod git_app;
#[cfg(test)]
mod tests;
mod web;

use std::path::{Path, PathBuf};
use std::process::Stdio;

use crate::process;
pub use git_app::GitApp;
pub use web::WebPage;

const DETACHED: &str = "(detached)";
const SHORT_ID: usize = 7;
const ORIGIN: &str = "origin";

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Changes {
    pub files: usize,
    pub added: u64,
    pub removed: u64,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Repository {
    pub branch: String,
    pub changes: Changes,
    pub web: Option<WebPage>,
    pub git_app: Option<GitApp>,
}

#[derive(Default)]
struct Status {
    commit: String,
    head: String,
    upstream: Option<(String, String)>,
    files: usize,
    first: Option<String>,
}

fn changed_path(line: &str) -> Option<&str> {
    let (kind, _) = line.split_once(' ')?;
    let before = match kind {
        "1" => 8,
        "2" => 9,
        "u" => 10,
        "?" => 1,
        _ => return None,
    };
    let path = line.splitn(before + 1, ' ').nth(before)?;
    let path = path.split('\t').next()?;
    let is_file = !path.starts_with('"') && !path.ends_with('/');
    is_file.then_some(path)
}

fn git(folder: &Path, args: &[&str]) -> Option<String> {
    let output = process::program(Path::new("git"))
        .current_dir(folder)
        .env("GIT_OPTIONAL_LOCKS", "0")
        .args(args)
        .stderr(Stdio::null())
        .output()
        .ok()?;
    let is_done = output.status.success();
    is_done.then(|| String::from_utf8_lossy(&output.stdout).into_owned())
}

fn status(text: &str) -> Status {
    let mut status = Status::default();
    for line in text.lines() {
        let Some(header) = line.strip_prefix("# ") else {
            status.files += 1;
            if status.first.is_none() {
                status.first = changed_path(line).map(str::to_string);
            }
            continue;
        };
        match header.split_once(' ') {
            Some(("branch.oid", id)) => status.commit = id.to_string(),
            Some(("branch.head", name)) => status.head = name.to_string(),
            Some(("branch.upstream", name)) => {
                status.upstream = name
                    .split_once('/')
                    .map(|(remote, branch)| (remote.to_string(), branch.to_string()));
            }
            _ => {}
        }
    }
    status
}

fn lines_changed(text: &str) -> (u64, u64) {
    let count = |cell: Option<&str>| cell.and_then(|cell| cell.parse::<u64>().ok()).unwrap_or(0);
    text.lines().fold((0, 0), |(added, removed), line| {
        let mut cells = line.split('\t');
        (added + count(cells.next()), removed + count(cells.next()))
    })
}

pub fn read(folder: &Path) -> Option<Repository> {
    let asked = [
        "-c",
        "status.relativePaths=false",
        "status",
        "--porcelain=v2",
        "--branch",
    ];
    let status = status(&git(folder, &asked)?);
    let diff = [
        "diff",
        "HEAD",
        "--numstat",
        "--no-ext-diff",
        "--no-textconv",
    ];
    let (added, removed) = git(folder, &diff).map_or((0, 0), |text| lines_changed(&text));
    let (remote, branch) = match &status.upstream {
        Some((remote, branch)) => (remote.as_str(), Some(branch.as_str())),
        None => (ORIGIN, None),
    };
    let web = git(folder, &["remote", "get-url", remote])
        .and_then(|address| web::page(address.trim(), branch));
    let root = git(folder, &["rev-parse", "--show-toplevel"])
        .map(|root| PathBuf::from(root.trim_end_matches(['\r', '\n'])));
    let git_app = root.and_then(|root| GitApp::find(root, status.first));
    let commit: String = status.commit.chars().take(SHORT_ID).collect();
    Some(Repository {
        branch: if status.head == DETACHED {
            format!("Detached at {commit}")
        } else {
            status.head
        },
        changes: Changes {
            files: status.files,
            added,
            removed,
        },
        web,
        git_app,
    })
}
