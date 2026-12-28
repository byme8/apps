use std::ffi::{CStr, OsString};
use std::io::{self, Error, ErrorKind};
use std::os::fd::OwnedFd;
use std::os::unix::ffi::OsStringExt;
use std::path::{Path, PathBuf};
use std::process::Command;

use crate::process;

const LOGIN: &str = "/usr/bin/login";
const STARTER: &str = "/bin/zsh";
#[cfg(not(test))]
const PLAIN: &str = "/bin/zsh";
const QUIET: &str = ".hushlogin";
#[cfg(test)]
const FIRST: &str = "export HOME=/var/empty; ";
#[cfg(not(test))]
const FIRST: &str = "";
const LONGEST_ACCOUNT: usize = 4096;

struct User {
    name: OsString,
    home: PathBuf,
    shell: PathBuf,
}

impl User {
    #[cfg(test)]
    fn of_process() -> io::Result<Self> {
        let user = account().ok_or_else(|| Error::other("the system names no user"))?;
        Ok(Self {
            home: "/var/empty".into(),
            shell: "/bin/sh".into(),
            ..user
        })
    }

    #[cfg(not(test))]
    fn of_process() -> io::Result<Self> {
        let account = account();
        let own = |name: &str, of_account: fn(&Self) -> OsString| {
            let own = std::env::var_os(name);
            own.or_else(|| account.as_ref().map(of_account))
        };
        let name = own("USER", |user| user.name.clone());
        let home = own("HOME", |user| user.home.clone().into());
        let shell = own("SHELL", |user| user.shell.clone().into());
        Ok(Self {
            name: name.ok_or_else(|| Error::other("the system names no user"))?,
            home: home.unwrap_or_default().into(),
            shell: shell.unwrap_or_else(|| PLAIN.into()).into(),
        })
    }
}

fn account() -> Option<User> {
    let mut texts = [0; LONGEST_ACCOUNT];
    let mut found = std::ptr::null_mut();
    // SAFETY: all fields of `passwd` are integers and pointers, for which zero is a valid value.
    let mut entry: libc::passwd = unsafe { std::mem::zeroed() };
    // SAFETY: the three pointers outlive the call and the length is that of the buffer.
    let failed = unsafe {
        let own = libc::getuid();
        libc::getpwuid_r(
            own,
            &raw mut entry,
            texts.as_mut_ptr(),
            texts.len(),
            &raw mut found,
        )
    };
    if failed != 0 || found.is_null() {
        return None;
    }
    let text = |field: *const libc::c_char| {
        // SAFETY: the call succeeded, so each field points to a text that ends within `texts`.
        let text = unsafe { CStr::from_ptr(field) };
        OsString::from_vec(text.to_bytes().to_vec())
    };
    Some(User {
        name: text(entry.pw_name),
        home: text(entry.pw_dir).into(),
        shell: text(entry.pw_shell).into(),
    })
}

fn as_login_shell(shell: &Path) -> OsString {
    let mut run = OsString::from(FIRST);
    run.push("exec -a -");
    run.push(shell.file_name().unwrap_or(shell.as_os_str()));
    run.push(" ");
    run.push(shell);
    run
}

pub fn command(folder: &Path, user_side: OwnedFd) -> io::Result<Command> {
    if !folder.is_dir() {
        let missing = format!("the folder {} is missing", folder.display());
        return Err(Error::new(ErrorKind::NotFound, missing));
    }
    let user = User::of_process()?;
    let is_quiet = user.home.join(QUIET).exists();
    let mut command = process::in_terminal(Path::new(LOGIN), user_side)?;
    command
        .arg(if is_quiet { "-qflp" } else { "-flp" })
        .arg(&user.name)
        .args([STARTER, "-fc"])
        .arg(as_login_shell(&user.shell))
        .current_dir(folder)
        .env("USER", &user.name)
        .env("HOME", &user.home)
        .env("TERM", "xterm-256color")
        .env("COLORTERM", "truecolor");
    Ok(command)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_shell_gets_the_name_of_a_login_shell() {
        let run = as_login_shell(Path::new("/opt/homebrew/bin/fish"));
        let run = run.to_string_lossy();
        assert_eq!(&run[FIRST.len()..], "exec -a -fish /opt/homebrew/bin/fish");
    }

    #[test]
    fn the_account_of_the_user_is_found_without_variables() {
        let user = account().expect("an account");
        assert!(user.home.is_dir());
        assert!(user.shell.is_absolute());
    }
}
