#[cfg(target_os = "macos")]
mod ending;
#[cfg(target_os = "macos")]
mod family;
#[cfg(target_os = "macos")]
mod processes;

use std::process::Child;

const FLAG: &str = "--guard";
const SHELL_FLAG: &str = "--guard-shell";

pub struct Guard(Option<Child>);

impl Guard {
    pub fn over(server: u32) -> Result<Self, String> {
        Self::start(FLAG, server)
    }

    pub fn over_shell(shell: u32) -> Result<Self, String> {
        Self::start(SHELL_FLAG, shell)
    }

    pub fn is_over(&mut self) -> bool {
        let guard = self.0.as_mut();
        guard.is_none_or(|guard| !matches!(guard.try_wait(), Ok(None)))
    }

    #[cfg(target_os = "macos")]
    fn start(flag: &str, leader: u32) -> Result<Self, String> {
        use std::io::Read;
        use std::os::unix::process::CommandExt;
        use std::process::Stdio;

        if cfg!(test) {
            return Ok(Self(None));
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
        let heard = child
            .stdout
            .take()
            .is_some_and(|mut said| said.read_exact(&mut ready).is_ok());
        let guard = Self(Some(child));
        heard
            .then_some(guard)
            .ok_or_else(|| format!("it ended before it watched {watched}"))
    }

    #[cfg(not(target_os = "macos"))]
    fn start(_: &str, _: u32) -> Result<Self, String> {
        Ok(Self(None))
    }
}

impl Drop for Guard {
    fn drop(&mut self) {
        if let Some(mut guard) = self.0.take() {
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
