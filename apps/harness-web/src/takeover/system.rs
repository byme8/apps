#[cfg(not(target_os = "macos"))]
use std::fs;
use std::fs::File;
use std::io;
use std::path::Path;

#[cfg(target_os = "macos")]
use std::ffi::CString;
#[cfg(target_os = "macos")]
use std::os::{fd::AsRawFd, unix::ffi::OsStrExt};

#[cfg(target_os = "macos")]
fn done(code: libc::c_int) -> io::Result<()> {
    if code == 0 {
        Ok(())
    } else {
        Err(io::Error::last_os_error())
    }
}

#[cfg(target_os = "macos")]
pub fn free(folder: &Path) -> io::Result<Option<u64>> {
    let path = CString::new(folder.as_os_str().as_bytes())?;
    let mut about = std::mem::MaybeUninit::<libc::statfs>::uninit();
    // SAFETY: the path ends with a zero byte, and `about` is read only after the call filled it.
    let about = unsafe {
        done(libc::statfs(path.as_ptr(), about.as_mut_ptr()))?;
        about.assume_init()
    };
    Ok(Some(about.f_bavail.saturating_mul(about.f_bsize.into())))
}

#[cfg(not(target_os = "macos"))]
pub fn free(_: &Path) -> io::Result<Option<u64>> {
    Ok(None)
}

#[cfg(target_os = "macos")]
pub fn rename_to_new(from: &Path, to: &Path) -> io::Result<()> {
    let from = CString::new(from.as_os_str().as_bytes())?;
    let to = CString::new(to.as_os_str().as_bytes())?;
    // SAFETY: both paths end with a zero byte and live until the call returns.
    done(unsafe { libc::renamex_np(from.as_ptr(), to.as_ptr(), libc::RENAME_EXCL) })
}

#[cfg(not(target_os = "macos"))]
pub fn rename_to_new(from: &Path, to: &Path) -> io::Result<()> {
    if fs::symlink_metadata(to).is_ok() {
        return Err(io::ErrorKind::AlreadyExists.into());
    }
    fs::rename(from, to)
}

#[cfg(target_os = "macos")]
pub fn push(file: &File) -> io::Result<()> {
    // SAFETY: the descriptor belongs to `file`, which is open during the call.
    done(unsafe { libc::fsync(file.as_raw_fd()) })
}

#[cfg(not(target_os = "macos"))]
pub fn push(file: &File) -> io::Result<()> {
    file.sync_all()
}

#[cfg(unix)]
pub fn link(target: &Path, at: &Path) -> io::Result<()> {
    std::os::unix::fs::symlink(target, at)
}

#[cfg(not(unix))]
pub fn link(target: &Path, at: &Path) -> io::Result<()> {
    std::os::windows::fs::symlink_file(target, at)
}

#[cfg(test)]
pub const END_AT: &str = "HARNESS_TEST_END_AT";

#[cfg(test)]
pub fn reached(point: &str) {
    if std::env::var(END_AT).is_ok_and(|end| end == point) {
        // SAFETY: a process may always send a signal to itself.
        unsafe { libc::kill(libc::getpid(), libc::SIGKILL) };
    }
}

#[cfg(not(test))]
pub fn reached(_: &str) {}
