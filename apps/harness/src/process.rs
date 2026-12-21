use std::path::Path;
use std::process::{Command, Stdio};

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
pub fn program(path: &Path) -> Command {
    let mut c = hidden(Command::new(path));
    c.stdin(Stdio::null());
    c
}
