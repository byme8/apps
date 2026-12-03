use std::path::PathBuf;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{Duration, Instant};

use super::cmd::{self, GitResult, StreamEnd};
use super::record::{Commit, format_arg, parse_commit};
use super::repo;

#[derive(Debug, Clone)]
pub enum LogScope {
    All,
    Revs(Vec<String>),
}

pub enum LogEvent {
    Chunk(Vec<Commit>),
    Done(GitResult<StreamEnd>),
}

pub struct LogHandle {
    cancel: Arc<AtomicBool>,
}

impl LogHandle {
    pub fn cancel(&self) {
        self.cancel.store(true, Ordering::Relaxed);
    }
}

impl Drop for LogHandle {
    fn drop(&mut self) {
        self.cancel();
    }
}

const CHUNK_MAX: usize = 1000;
const CHUNK_INTERVAL: Duration = Duration::from_millis(40);

pub fn spawn_log(
    repo: PathBuf,
    scope: LogScope,
    mut on_event: impl FnMut(LogEvent) + Send + 'static,
) -> LogHandle {
    let cancel = Arc::new(AtomicBool::new(false));
    let flag = cancel.clone();
    std::thread::spawn(move || {
        let format = format_arg();
        let mut args = vec![
            "log",
            "--topo-order",
            "-z",
            "--decorate=full",
            format.as_str(),
        ];
        let revs: Vec<String> = match &scope {
            LogScope::All => {
                args.extend(["--branches", "--remotes", "--tags", "--end-of-options"]);
                let has_head = repo::head(&repo).is_ok_and(|h| h.hash.is_some());
                if has_head {
                    vec!["HEAD".to_string()]
                } else {
                    Vec::new()
                }
            }
            LogScope::Revs(r) => {
                args.push("--end-of-options");
                r.clone()
            }
        };
        args.extend(revs.iter().map(String::as_str));
        args.push("--");
        let mut chunk = Vec::with_capacity(CHUNK_MAX);
        let mut last = Instant::now();
        let result = cmd::stream_records(&repo, &args, &flag, |record| {
            if let Some(commit) = parse_commit(record) {
                chunk.push(commit);
            }
            if chunk.len() >= CHUNK_MAX || (!chunk.is_empty() && last.elapsed() >= CHUNK_INTERVAL) {
                on_event(LogEvent::Chunk(std::mem::take(&mut chunk)));
                last = Instant::now();
            }
        });
        if !chunk.is_empty() && result.is_ok() {
            on_event(LogEvent::Chunk(chunk));
        }
        on_event(LogEvent::Done(result));
    });
    LogHandle { cancel }
}
