#[cfg(target_os = "macos")]
mod family;
#[cfg(target_os = "macos")]
mod processes;

use std::process::Child;

const FLAG: &str = "--guard";

pub struct Guard(Option<Child>);

impl Guard {
    #[cfg(target_os = "macos")]
    pub fn over(server: u32) -> Result<Self, String> {
        use std::io::Read;
        use std::os::unix::process::CommandExt;
        use std::process::Stdio;

        if cfg!(test) {
            return Ok(Self(None));
        }
        let own = std::env::current_exe().map_err(|e| e.to_string())?;
        let mut child = crate::process::program(&own)
            .args([FLAG, &server.to_string()])
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .process_group(0)
            .spawn()
            .map_err(|e| e.to_string())?;
        let mut ready = [0u8; family::READY.len()];
        let heard = child
            .stdout
            .take()
            .is_some_and(|mut said| said.read_exact(&mut ready).is_ok());
        let guard = Self(Some(child));
        heard
            .then_some(guard)
            .ok_or_else(|| "it ended before it watched the agent server".to_string())
    }

    #[cfg(not(target_os = "macos"))]
    pub fn over(_server: u32) -> Result<Self, String> {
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
    if args.next().as_deref() != Some(FLAG) {
        return;
    }
    #[cfg(target_os = "macos")]
    if let Some(server) = args.next().and_then(|pid| pid.parse().ok()) {
        family::outlive(server);
    }
    std::process::exit(0);
}
