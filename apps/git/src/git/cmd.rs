use std::fmt;
use std::io::{BufRead, BufReader, Read, Write};
use std::path::Path;
use std::process::{Command, Output, Stdio};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Duration;

#[derive(Debug, Clone)]
pub struct GitError {
    pub message: String,
}

impl GitError {
    pub fn new(message: impl Into<String>) -> Self {
        Self {
            message: message.into(),
        }
    }
}

impl fmt::Display for GitError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.message)
    }
}

impl std::error::Error for GitError {}

impl From<std::io::Error> for GitError {
    fn from(e: std::io::Error) -> Self {
        Self::new(format!("cannot run git: {e}"))
    }
}

pub type GitResult<T> = Result<T, GitError>;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StreamEnd {
    Done,
    Cancelled,
}

#[cfg(windows)]
fn hidden(mut c: Command) -> Command {
    use std::os::windows::process::CommandExt;
    const CREATE_NO_WINDOW: u32 = 0x0800_0000;
    c.creation_flags(CREATE_NO_WINDOW);
    c
}

#[cfg(not(windows))]
fn hidden(c: Command) -> Command {
    c
}

#[allow(clippy::disallowed_methods)]
pub fn command(repo: &Path) -> Command {
    let mut c = hidden(Command::new(super::binary::git_binary()));
    c.arg("-C")
        .arg(repo)
        .args([
            "-c",
            "color.ui=false",
            "-c",
            "core.quotePath=false",
            "--no-pager",
        ])
        .env("GIT_OPTIONAL_LOCKS", "0")
        .env("GIT_TERMINAL_PROMPT", "0")
        .stdin(Stdio::null());
    c
}

pub fn output_codes(repo: &Path, args: &[&str], ok: &[i32]) -> GitResult<(i32, Vec<u8>)> {
    let out = command(repo).args(args).output()?;
    let code = out.status.code().unwrap_or(-1);
    if ok.contains(&code) {
        return Ok((code, out.stdout));
    }
    let stderr = String::from_utf8_lossy(&out.stderr).trim().to_string();
    Err(GitError::new(stderr))
}

#[allow(clippy::disallowed_methods)]
pub fn program(path: &Path) -> Command {
    let mut c = hidden(Command::new(path));
    c.stdin(Stdio::null());
    c
}

pub use super::piped::{Piped, spawn_piped};

pub fn output_piped(mut c: Command, input: &[u8]) -> std::io::Result<Output> {
    let mut child = c
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()?;
    let mut stdin = child.stdin.take().expect("piped");
    std::thread::scope(|scope| {
        let writer = scope.spawn(move || stdin.write_all(input));
        let out = child.wait_with_output();
        let _ = writer.join();
        out
    })
}

pub fn output_with_stdin(repo: &Path, args: &[&str], input: &[u8]) -> GitResult<Vec<u8>> {
    let mut c = command(repo);
    c.args(args);
    let out = output_piped(c, input)?;
    if out.status.success() {
        return Ok(out.stdout);
    }
    Err(GitError::new(lossy(&out.stderr).trim()))
}

pub fn output(repo: &Path, args: &[&str]) -> GitResult<Vec<u8>> {
    output_codes(repo, args, &[0]).map(|(_, out)| out)
}

pub fn text(repo: &Path, args: &[&str]) -> GitResult<String> {
    Ok(String::from_utf8_lossy(&output(repo, args)?).into_owned())
}

pub fn split_nul(bytes: &[u8]) -> Vec<&[u8]> {
    let mut parts: Vec<&[u8]> = bytes.split(|b| *b == 0).collect();
    if parts.last().is_some_and(|p| p.is_empty()) {
        parts.pop();
    }
    parts
}

pub fn lossy(bytes: &[u8]) -> String {
    String::from_utf8_lossy(bytes).into_owned()
}

const STDERR_CAP: usize = 64 * 1024;
const CANCEL_POLL: Duration = Duration::from_millis(50);

fn drain_stderr(mut source: impl Read) -> String {
    let mut kept = Vec::new();
    let mut chunk = [0u8; 8192];
    while let Ok(n) = source.read(&mut chunk) {
        if n == 0 {
            break;
        }
        let room = STDERR_CAP.saturating_sub(kept.len());
        kept.extend_from_slice(&chunk[..n.min(room)]);
    }
    lossy(&kept)
}

fn read_records(
    stdout: impl Read,
    cancel: &AtomicBool,
    on_record: &mut impl FnMut(&[u8]),
) -> std::io::Result<bool> {
    let mut reader = BufReader::with_capacity(1 << 16, stdout);
    let mut buf = Vec::new();
    loop {
        if cancel.load(Ordering::Relaxed) {
            return Ok(false);
        }
        buf.clear();
        if reader.read_until(0, &mut buf)? == 0 {
            return Ok(true);
        }
        if buf.last() == Some(&0) {
            buf.pop();
        }
        on_record(&buf);
    }
}

pub fn stream_records(
    repo: &Path,
    args: &[&str],
    cancel: &AtomicBool,
    mut on_record: impl FnMut(&[u8]),
) -> GitResult<StreamEnd> {
    let mut spawned = command(repo)
        .args(args)
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()?;
    let stdout = spawned.stdout.take().expect("piped");
    let stderr = spawned.stderr.take().expect("piped");
    let child = Arc::new(Mutex::new(Some(spawned)));
    let finished = AtomicBool::new(false);
    std::thread::scope(|scope| {
        let errors = scope.spawn(|| drain_stderr(stderr));
        let watcher_child = child.clone();
        let watcher = scope.spawn(|| {
            let watched = watcher_child;
            while !finished.load(Ordering::Relaxed) {
                if cancel.load(Ordering::Relaxed) {
                    if let Some(c) = watched.lock().unwrap().as_mut() {
                        let _ = c.kill();
                    }
                    return;
                }
                std::thread::park_timeout(CANCEL_POLL);
            }
        });
        let read = read_records(stdout, cancel, &mut on_record);
        finished.store(true, Ordering::Relaxed);
        watcher.thread().unpark();
        let mut owned = child.lock().unwrap().take().expect("child is taken once");
        let complete = matches!(read, Ok(true));
        if !complete {
            let _ = owned.kill();
        }
        let status = owned.wait();
        let stderr = errors.join().unwrap_or_default();
        if cancel.load(Ordering::Relaxed) {
            return Ok(StreamEnd::Cancelled);
        }
        read?;
        let status = status?;
        if status.success() {
            Ok(StreamEnd::Done)
        } else {
            Err(GitError::new(stderr.trim()))
        }
    })
}
