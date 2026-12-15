mod age;
mod message;
mod t3;

#[cfg(test)]
pub mod fake;
#[cfg(test)]
mod t3_tests;
#[cfg(test)]
mod tests;

use std::path::PathBuf;

pub use age::ago;
pub use message::{Snippet, compose};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ThreadState {
    Running,
    Waiting,
    Idle,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct HarnessThread {
    pub harness: &'static str,
    pub id: String,
    pub title: String,
    pub state: ThreadState,
    pub project: String,
    pub updated: Option<i64>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ProjectThreads {
    pub project: String,
    pub threads: Vec<HarnessThread>,
}

pub trait Harness: Sync {
    fn name(&self) -> &'static str;
    fn available(&self) -> bool;
    fn threads(&self, repos: &[PathBuf]) -> Result<Vec<HarnessThread>, String>;
    fn send(&self, thread: &str, message: &str) -> Result<(), String>;
}

#[cfg_attr(test, allow(dead_code))]
static HARNESSES: [&dyn Harness; 1] = [&t3::T3Code];

#[cfg(not(test))]
fn harnesses() -> &'static [&'static dyn Harness] {
    &HARNESSES
}

#[cfg(test)]
fn harnesses() -> &'static [&'static dyn Harness] {
    &[&fake::Fake]
}

fn find(name: &str) -> Result<&'static dyn Harness, String> {
    harnesses()
        .iter()
        .copied()
        .find(|h| h.name() == name)
        .ok_or_else(|| format!("{name} is not supported."))
}

pub fn available() -> Vec<&'static str> {
    harnesses()
        .iter()
        .filter(|h| h.available())
        .map(|h| h.name())
        .collect()
}

pub fn group(threads: Vec<HarnessThread>) -> Vec<ProjectThreads> {
    let mut groups: Vec<ProjectThreads> = Vec::new();
    for t in threads {
        match groups.iter_mut().find(|g| g.project == t.project) {
            Some(g) => g.threads.push(t),
            None => groups.push(ProjectThreads {
                project: t.project.clone(),
                threads: vec![t],
            }),
        }
    }
    for g in &mut groups {
        g.threads.sort_by_key(|t| std::cmp::Reverse(t.updated));
    }
    groups.sort_by_key(|g| std::cmp::Reverse(g.threads.first().and_then(|t| t.updated)));
    groups
}

pub fn list(harness: &str, repos: &[PathBuf]) -> Result<Vec<ProjectThreads>, String> {
    find(harness)?.threads(repos).map(group)
}

pub fn send(thread: &HarnessThread, message: &str) -> Result<(), String> {
    find(thread.harness)?.send(&thread.id, message)
}
