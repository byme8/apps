#[cfg(target_os = "macos")]
mod details;
#[cfg(target_os = "macos")]
mod ending;
#[cfg(target_os = "macos")]
mod family;
#[cfg(target_os = "macos")]
mod lifeline;
#[cfg(target_os = "macos")]
mod origins;
#[cfg(target_os = "macos")]
mod processes;
#[cfg(target_os = "macos")]
mod survivors;
pub mod told;

use std::io::{BufRead, BufReader, Write};
use std::process::{Child, ChildStdout};

use told::{EndedShell, Survivor};

const FLAG: &str = "--guard";
const SHELL_FLAG: &str = "--guard-shell";

#[derive(Default)]
pub struct Guard {
    child: Option<Child>,
    said: Option<ChildStdout>,
}

impl Guard {
    pub fn over(server: u32) -> Result<Self, String> {
        Self::start(FLAG, server)
    }

    pub fn over_shell(shell: u32) -> Result<Self, String> {
        Self::start(SHELL_FLAG, shell)
    }

    pub fn is_over(&mut self) -> bool {
        let guard = self.child.as_mut();
        guard.is_none_or(|guard| !matches!(guard.try_wait(), Ok(None)))
    }

    pub fn follow(&mut self, mut told: impl FnMut(Vec<Survivor>) + Send + 'static) {
        let Some(said) = self.said.take() else {
            return;
        };
        std::thread::spawn(move || {
            for line in BufReader::new(said).lines().map_while(Result::ok) {
                if let Ok(survivors) = serde_json::from_str(&line) {
                    told(survivors);
                }
            }
        });
    }

    pub fn end(&mut self, pid: i32) {
        self.say(&format!("stop {pid}\n"));
    }

    pub fn end_shells(&mut self, shells: &[EndedShell]) {
        let lines = shells.iter();
        let lines = lines.map(|EndedShell { pid, ended }| format!("shell {pid} {ended}\n"));
        self.say(&lines.collect::<String>());
    }

    fn say(&mut self, lines: &str) {
        let guard = self.child.as_mut();
        if let Some(stdin) = guard.and_then(|guard| guard.stdin.as_mut()) {
            let _ = stdin.write_all(lines.as_bytes());
        }
    }

    #[cfg(target_os = "macos")]
    fn start(flag: &str, leader: u32) -> Result<Self, String> {
        use std::io::Read;
        use std::os::unix::process::CommandExt;
        use std::process::Stdio;

        if cfg!(test) {
            return Ok(Self::default());
        }
        let watched = if flag == FLAG {
            "the agent server"
        } else {
            "the shell"
        };
        let own = std::env::current_exe().map_err(|e| e.to_string())?;
        let mut child = crate::process::program(&own)
            .args([flag, &leader.to_string()])
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .process_group(0)
            .spawn()
            .map_err(|e| e.to_string())?;
        let mut ready = [0u8; ending::READY.len()];
        let mut said = child.stdout.take();
        let heard = said
            .as_mut()
            .is_some_and(|said| said.read_exact(&mut ready).is_ok());
        let guard = Self {
            child: Some(child),
            said,
        };
        heard
            .then_some(guard)
            .ok_or_else(|| format!("it ended before it watched {watched}"))
    }

    #[cfg(not(target_os = "macos"))]
    fn start(_: &str, _: u32) -> Result<Self, String> {
        Ok(Self::default())
    }
}

impl Drop for Guard {
    fn drop(&mut self) {
        if let Some(mut guard) = self.child.take() {
            std::thread::spawn(move || guard.wait());
        }
    }
}

pub fn run_if_asked() {
    let mut args = std::env::args().skip(1);
    let flag = args.next();
    let is_over_shell = flag.as_deref() == Some(SHELL_FLAG);
    if flag.as_deref() != Some(FLAG) && !is_over_shell {
        return;
    }
    #[cfg(target_os = "macos")]
    if let Some(leader) = args.next().and_then(|pid| pid.parse().ok()) {
        let leads = if is_over_shell {
            ending::Leads::Shell
        } else {
            ending::Leads::Server
        };
        ending::outlive(leader, leads);
    }
    std::process::exit(0);
}
