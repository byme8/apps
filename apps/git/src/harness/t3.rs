use std::path::{Path, PathBuf};
use std::process::Output;

use serde::Deserialize;

use super::age::epoch;
use super::{Harness, HarnessThread, ThreadState};
use crate::git::cmd;

pub struct T3Code;

pub const NAME: &str = "T3 Code";

const NO_PROJECT: &str = "No T3 Code project matches";

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub(super) struct Listed {
    thread_id: String,
    project_id: String,
    title: String,
    status: String,
    #[serde(default)]
    updated_at: String,
    #[serde(default)]
    settled: bool,
    #[serde(default)]
    parent_thread_id: Option<String>,
}

pub(super) fn parse(json: &[u8]) -> Result<Vec<(String, HarnessThread)>, String> {
    let listed: Vec<Listed> = serde_json::from_slice(json).map_err(|e| e.to_string())?;
    Ok(listed
        .into_iter()
        .filter(|t| !t.settled && t.parent_thread_id.is_none())
        .map(|t| {
            let thread = HarnessThread {
                harness: NAME,
                id: t.thread_id,
                title: t.title,
                state: match t.status.as_str() {
                    "running" => ThreadState::Running,
                    "waiting" => ThreadState::Waiting,
                    _ => ThreadState::Idle,
                },
                project: String::new(),
                updated: epoch(&t.updated_at),
            };
            (t.project_id, thread)
        })
        .collect())
}

fn folder_name(path: &Path) -> String {
    path.file_name().map_or_else(
        || path.to_string_lossy().into_owned(),
        |n| n.to_string_lossy().into_owned(),
    )
}

pub(super) fn merge(found: Vec<(PathBuf, Vec<(String, HarnessThread)>)>) -> Vec<HarnessThread> {
    let mut roots: Vec<(String, PathBuf)> = Vec::new();
    for (path, threads) in &found {
        for (project, _) in threads {
            match roots.iter_mut().find(|(p, _)| p == project) {
                Some((_, root)) if root.as_os_str().len() <= path.as_os_str().len() => {}
                Some((_, root)) => *root = path.clone(),
                None => roots.push((project.clone(), path.clone())),
            }
        }
    }
    let mut merged: Vec<HarnessThread> = Vec::new();
    for (project, mut thread) in found.into_iter().flat_map(|(_, t)| t) {
        if merged.iter().any(|t| t.id == thread.id) {
            continue;
        }
        let root = roots.iter().find(|(p, _)| *p == project);
        thread.project = root.map(|(_, path)| folder_name(path)).unwrap_or(project);
        merged.push(thread);
    }
    merged
}

fn launcher() -> Option<PathBuf> {
    let home = std::env::var_os(if cfg!(windows) { "USERPROFILE" } else { "HOME" })?;
    let file = if cfg!(windows) { "t3.cmd" } else { "t3" };
    let path = PathBuf::from(home).join(".t3").join("bin").join(file);
    path.is_file().then_some(path)
}

fn run(args: &[&str], input: Option<&[u8]>) -> Result<Vec<u8>, String> {
    let path = launcher().ok_or("the t3 command is not installed")?;
    let mut c = cmd::program(&path);
    c.args(args);
    let out: Output = match input {
        Some(input) => cmd::output_piped(c, input),
        None => c.output(),
    }
    .map_err(|e| format!("cannot run t3: {e}"))?;
    if out.status.success() {
        return Ok(out.stdout);
    }
    let stderr = String::from_utf8_lossy(&out.stderr).trim().to_string();
    if stderr.is_empty() {
        return Err(String::from_utf8_lossy(&out.stdout).trim().to_string());
    }
    Err(stderr)
}

fn project_threads(repo: &Path) -> Result<Vec<(String, HarnessThread)>, String> {
    let repo = repo.to_string_lossy();
    let out = run(&["thread", "list", "--json", "--project", &repo], None)?;
    parse(&out).map_err(|_| String::from_utf8_lossy(&out).trim().to_string())
}

impl Harness for T3Code {
    fn name(&self) -> &'static str {
        NAME
    }

    fn available(&self) -> bool {
        launcher().is_some()
    }

    fn threads(&self, repos: &[PathBuf]) -> Result<Vec<HarnessThread>, String> {
        let results: Vec<_> = std::thread::scope(|scope| {
            let jobs: Vec<_> = repos
                .iter()
                .map(|r| (r, scope.spawn(|| project_threads(r))))
                .collect();
            jobs.into_iter()
                .map(|(r, job)| {
                    (
                        r.clone(),
                        job.join().unwrap_or_else(|_| Err("t3 failed".into())),
                    )
                })
                .collect()
        });
        let mut found = Vec::new();
        let mut error = None;
        for (repo, result) in results {
            match result {
                Ok(threads) => found.push((repo, threads)),
                Err(e) if e.starts_with(NO_PROJECT) => {}
                Err(e) => error = error.or(Some(e)),
            }
        }
        match (found.is_empty(), error) {
            (true, Some(e)) => Err(e),
            (true, None) => Err("none of these repositories is a T3 Code project".into()),
            _ => Ok(merge(found)),
        }
    }

    fn send(&self, thread: &str, message: &str) -> Result<(), String> {
        run(&["thread", "send", thread, "-"], Some(message.as_bytes())).map(drop)
    }
}
