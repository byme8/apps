#[cfg(target_os = "macos")]
use std::io;
#[cfg(target_os = "macos")]
use std::os::fd::OwnedFd;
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

#[cfg(target_os = "macos")]
fn own_the_terminal() -> io::Result<()> {
    const USUAL: [libc::c_int; 6] = [
        libc::SIGCHLD,
        libc::SIGHUP,
        libc::SIGINT,
        libc::SIGQUIT,
        libc::SIGTERM,
        libc::SIGALRM,
    ];
    // SAFETY: all three are plain system calls that may be made between fork and exec, and stdin is the terminal.
    unsafe {
        if libc::setsid() < 0 || libc::ioctl(libc::STDIN_FILENO, libc::TIOCSCTTY.into(), 0) < 0 {
            return Err(io::Error::last_os_error());
        }
        for signal in USUAL {
            libc::signal(signal, libc::SIG_DFL);
        }
    }
    Ok(())
}

#[cfg(target_os = "macos")]
pub fn in_terminal(path: &Path, user_side: OwnedFd) -> io::Result<Command> {
    use std::os::unix::process::CommandExt;
    let mut c = program(path);
    c.stdin(user_side.try_clone()?)
        .stdout(user_side.try_clone()?)
        .stderr(user_side);
    // SAFETY: the function only makes system calls that are safe in a process that has just been forked.
    unsafe { c.pre_exec(own_the_terminal) };
    Ok(c)
}
