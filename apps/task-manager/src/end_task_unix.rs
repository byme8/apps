#[cfg(not(target_os = "macos"))]
use std::path::Path;
use std::process::Command;

use super::{Failure, Outcome, sentence_part};
use crate::sample::Identity;

pub fn end(id: Identity) -> Outcome {
    if id.pid <= 1 {
        return Outcome::Failed(Failure::AccessDenied);
    }
    // SAFETY: kill with a positive pid and SIGKILL has no memory preconditions.
    let rc = unsafe { libc::kill(id.pid as libc::pid_t, libc::SIGKILL) };
    if rc == 0 {
        return Outcome::Ended;
    }
    let err = std::io::Error::last_os_error();
    match err.raw_os_error() {
        Some(libc::ESRCH) => Outcome::Gone,
        Some(libc::EPERM) => Outcome::Failed(Failure::AccessDenied),
        _ => Outcome::Failed(Failure::Other(sentence_part(&err.to_string()))),
    }
}

pub fn open_location(path: &str) -> Result<(), String> {
    #[cfg(target_os = "macos")]
    let spawn = Command::new("open").arg("-R").arg(path).spawn();
    #[cfg(not(target_os = "macos"))]
    let spawn = {
        let p = Path::new(path);
        Command::new("xdg-open")
            .arg(p.parent().unwrap_or(p))
            .spawn()
    };
    spawn.map(drop).map_err(|e| sentence_part(&e.to_string()))
}
