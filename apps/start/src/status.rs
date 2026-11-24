use std::io::Read;
#[cfg(unix)]
use std::os::unix::process::CommandExt;
#[cfg(target_os = "windows")]
use std::os::windows::process::CommandExt;
use std::process::{Command, Stdio};
use std::sync::Arc;
use std::time::{Duration, Instant};

use serde_json::Value;

use crate::status_job::Job;

#[cfg(target_os = "windows")]
const CREATE_NO_WINDOW: u32 = 0x0800_0000;
const TIMEOUT: Duration = Duration::from_secs(5);

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum StatusResult {
    Text(String),
    Error(String),
}

pub struct StatusRun {
    pub rx: flume::Receiver<StatusResult>,
    job: Option<Arc<Job>>,
}

impl Drop for StatusRun {
    fn drop(&mut self) {
        if let Some(job) = &self.job {
            job.terminate();
        }
    }
}

pub fn run(line: &str, display: &str) -> StatusRun {
    let (tx, rx) = flume::bounded(1);
    let job = match Job::new() {
        Ok(job) => Arc::new(job),
        Err(e) => {
            tx.send(StatusResult::Error(e.to_string())).ok();
            return StatusRun { rx, job: None };
        }
    };
    let failed = tx.clone();
    let (line, display) = (line.to_string(), display.to_string());
    let worker = job.clone();
    let spawned = std::thread::Builder::new()
        .name("status".into())
        .spawn(move || tx.send(execute(&line, &display, &worker)).ok());
    if let Err(e) = spawned {
        failed.send(StatusResult::Error(e.to_string())).ok();
    }
    StatusRun { rx, job: Some(job) }
}

fn drain<R: Read + Send + 'static>(mut pipe: R) -> flume::Receiver<Vec<u8>> {
    let (tx, rx) = flume::bounded(1);
    std::thread::spawn(move || {
        let mut buf = Vec::new();
        pipe.read_to_end(&mut buf).ok();
        tx.send(buf).ok();
    });
    rx
}

fn spawn_shell(line: &str) -> std::io::Result<std::process::Child> {
    #[cfg(target_os = "windows")]
    {
        Command::new("cmd")
            .raw_arg(format!("/S /C \"{line}\""))
            .creation_flags(CREATE_NO_WINDOW)
            .stdin(Stdio::null())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
    }
    #[cfg(unix)]
    {
        Command::new("/bin/sh")
            .arg("-c")
            .arg(line)
            .process_group(0)
            .stdin(Stdio::null())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
    }
}

fn execute(line: &str, display: &str, job: &Job) -> StatusResult {
    let mut child = match spawn_shell(line) {
        Ok(c) => c,
        Err(e) => return StatusResult::Error(e.to_string()),
    };
    if let Err(e) = job.assign(&child) {
        child.kill().ok();
        child.wait().ok();
        return StatusResult::Error(e.to_string());
    }
    let out = child.stdout.take().map(drain);
    let err = child.stderr.take().map(drain);
    let start = Instant::now();
    let timed_out = || {
        job.terminate();
        StatusResult::Error("Timed out".into())
    };
    let status = loop {
        match child.try_wait() {
            Ok(Some(s)) => break s,
            Ok(None) if start.elapsed() >= TIMEOUT => {
                job.terminate();
                child.wait().ok();
                return timed_out();
            }
            Ok(None) => std::thread::sleep(Duration::from_millis(20)),
            Err(e) => {
                job.terminate();
                child.kill().ok();
                child.wait().ok();
                return StatusResult::Error(e.to_string());
            }
        }
    };
    let read = |rx: Option<flume::Receiver<Vec<u8>>>| {
        let left = TIMEOUT.saturating_sub(start.elapsed());
        let bytes = match rx {
            Some(rx) => rx.recv_timeout(left).ok(),
            None => Some(Vec::new()),
        };
        bytes.map(|b| String::from_utf8_lossy(&b).into_owned())
    };
    let (Some(stdout), Some(stderr)) = (read(out), read(err)) else {
        return timed_out();
    };
    let (text, missing) = render_checked(display, &stdout);
    let json = serde_json::from_str::<Value>(stdout.trim()).is_ok();
    if status.success() || json {
        let Some(path) = missing else {
            return StatusResult::Text(text);
        };
        if status.success() {
            let reason = json_error(&stdout)
                .or_else(|| first_line(&stderr).map(str::to_string))
                .unwrap_or_else(|| format!("No value for {path}"));
            return StatusResult::Error(reason);
        }
    }
    let code = status.code().map_or("?".to_string(), |c| c.to_string());
    match first_line(&stderr).or_else(|| first_line(&stdout)) {
        Some(l) => StatusResult::Error(format!("Exit code {code}: {l}")),
        None => StatusResult::Error(format!("Exit code {code}")),
    }
}

fn first_line(text: &str) -> Option<&str> {
    text.lines().map(str::trim).find(|l| !l.is_empty())
}

#[cfg(test)]
fn render(display: &str, output: &str) -> String {
    render_checked(display, output).0
}

fn render_checked(display: &str, output: &str) -> (String, Option<String>) {
    let plain = || first_line(output).unwrap_or_default().to_string();
    let Ok(json) = serde_json::from_str::<Value>(output.trim()) else {
        return (plain(), None);
    };
    if display.trim().is_empty() {
        return (plain(), None);
    }
    let mut missing = None;
    let mut result = String::new();
    let mut rest = display;
    while let Some(open) = rest.find('{') {
        let Some(len) = rest[open..].find('}') else {
            break;
        };
        result.push_str(&rest[..open]);
        let path = rest[open + 1..open + len].trim();
        match lookup(&json, path) {
            Some(v) => result.push_str(&v),
            None => {
                missing.get_or_insert_with(|| path.to_string());
                result.push('?');
            }
        }
        rest = &rest[open + len + 1..];
    }
    result.push_str(rest);
    (result, missing)
}

fn lookup(json: &Value, path: &str) -> Option<String> {
    let mut cur = json;
    for seg in path.split('.') {
        cur = match cur {
            Value::Array(a) => a.get(seg.parse::<usize>().ok()?)?,
            Value::Object(o) => o.get(seg)?,
            _ => return None,
        };
    }
    Some(match cur {
        Value::String(s) => s.clone(),
        v => v.to_string(),
    })
}

fn json_error(output: &str) -> Option<String> {
    fn find(v: &Value) -> Option<String> {
        match v {
            Value::Object(o) => {
                for key in ["error_message", "error", "message", "errors"] {
                    match o.get(key) {
                        Some(Value::String(s)) if !s.is_empty() => return Some(s.clone()),
                        Some(Value::Object(e)) => {
                            if let Some((src, Value::String(m))) = e.iter().next() {
                                return Some(format!("{src}: {m}"));
                            }
                        }
                        _ => {}
                    }
                }
                o.values().find_map(find)
            }
            Value::Array(a) => a.iter().find_map(find),
            _ => None,
        }
    }
    find(&serde_json::from_str(output.trim()).ok()?)
}

#[cfg(test)]
#[path = "status_tests.rs"]
mod tests;
