use gpui::SharedString;

use crate::sample::Identity;

#[cfg(target_os = "windows")]
#[path = "end_task_win.rs"]
mod imp;
#[cfg(not(target_os = "windows"))]
#[path = "end_task_unix.rs"]
mod imp;

pub use imp::{end, open_location};

const CRITICAL: [&str; 12] = [
    "system",
    "registry",
    "smss.exe",
    "csrss.exe",
    "wininit.exe",
    "winlogon.exe",
    "services.exe",
    "lsass.exe",
    "kernel_task",
    "launchd",
    "windowserver",
    "loginwindow",
];
const SVCHOST_PATH: &str = r"C:\Windows\System32\svchost.exe";

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Outcome {
    Ended,
    Gone,
    Failed(Failure),
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Failure {
    AccessDenied,
    Other(String),
}

impl Failure {
    fn reason(&self) -> &str {
        match self {
            Failure::AccessDenied => "access denied",
            Failure::Other(text) => text,
        }
    }
}

pub fn sentence_part(text: &str) -> String {
    let text = text.split(" (os error").next().unwrap_or(text);
    let text = text.trim().trim_end_matches('.');
    let mut chars = text.chars();
    match chars.next() {
        Some(c) => c.to_lowercase().chain(chars).collect(),
        None => "unknown error".to_owned(),
    }
}

pub fn critical(name: &str, exe: &str) -> bool {
    let name = name.to_lowercase();
    CRITICAL.contains(&name.as_str())
        || (name == "svchost.exe" && (exe.is_empty() || exe.eq_ignore_ascii_case(SVCHOST_PATH)))
}

pub fn end_all(targets: Vec<(Identity, SharedString)>) -> Vec<(SharedString, Outcome)> {
    targets
        .into_iter()
        .map(|(id, name)| (name, end(id)))
        .collect()
}

pub fn summary(results: &[(SharedString, Outcome)], elevated: bool) -> (String, bool) {
    let n = results.len();
    let failures: Vec<&Failure> = results
        .iter()
        .filter_map(|(_, o)| match o {
            Outcome::Failed(f) => Some(f),
            _ => None,
        })
        .collect();
    let Some(first) = failures.first() else {
        return match results {
            [(name, _)] => (format!("Ended {name}."), false),
            _ => (format!("Ended {n} processes."), false),
        };
    };
    let reason = first.reason();
    let failed = failures.len();
    let mut text = match results {
        [(name, _)] => format!("Could not end {name}: {reason}."),
        _ if failed == n => format!("Could not end {n} processes: {reason}."),
        _ => format!(
            "Ended {} of {n} processes. {failed} could not be ended: {reason}.",
            n - failed
        ),
    };
    if !elevated && failures.iter().all(|f| **f == Failure::AccessDenied) {
        text.push_str(if failed == 1 {
            " It needs administrator rights. Use Restart as administrator."
        } else {
            " They need administrator rights. Use Restart as administrator."
        });
    }
    (text, true)
}
