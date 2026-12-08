use std::path::Path;
use std::process::Stdio;

use super::cmd::program;

pub struct Piped {
    pub child: std::process::Child,
    pub stdin: Option<std::process::ChildStdin>,
    pub stdout: Option<std::process::ChildStdout>,
    #[cfg(windows)]
    _job: Option<job::Job>,
}

impl Drop for Piped {
    fn drop(&mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}

pub fn spawn_piped(
    path: &Path,
    args: &[String],
    envs: &[(&str, std::ffi::OsString)],
    dir: &Path,
) -> std::io::Result<Piped> {
    let mut child = program(path)
        .args(args)
        .envs(envs.iter().map(|(k, v)| (k, v)))
        .current_dir(dir)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()?;
    Ok(Piped {
        #[cfg(windows)]
        _job: job::Job::kill_tree_on_close(&child),
        stdin: child.stdin.take(),
        stdout: child.stdout.take(),
        child,
    })
}

#[cfg(windows)]
mod job {
    use std::os::windows::io::AsRawHandle;

    use windows_sys::Win32::Foundation::{CloseHandle, HANDLE};
    use windows_sys::Win32::System::JobObjects::{
        AssignProcessToJobObject, CreateJobObjectW, JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE,
        JOBOBJECT_EXTENDED_LIMIT_INFORMATION, JobObjectExtendedLimitInformation,
        SetInformationJobObject,
    };

    pub struct Job(isize);

    impl Job {
        pub fn kill_tree_on_close(child: &std::process::Child) -> Option<Job> {
            // SAFETY: both pointer arguments may be null: no security attributes, an unnamed job.
            let handle = unsafe { CreateJobObjectW(std::ptr::null(), std::ptr::null()) };
            if handle.is_null() {
                return None;
            }
            let job = Job(handle as isize);
            let mut info = JOBOBJECT_EXTENDED_LIMIT_INFORMATION::default();
            info.BasicLimitInformation.LimitFlags = JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE;
            let size = std::mem::size_of::<JOBOBJECT_EXTENDED_LIMIT_INFORMATION>() as u32;
            // SAFETY: `handle` is a live job handle owned by `job`; `info` outlives the call and
            // `size` is its exact size, as JobObjectExtendedLimitInformation requires.
            let limited = unsafe {
                SetInformationJobObject(
                    handle,
                    JobObjectExtendedLimitInformation,
                    (&raw const info).cast(),
                    size,
                )
            };
            // SAFETY: `handle` is a live job handle and the child's process handle stays open
            // while `child` is borrowed.
            let assigned =
                unsafe { AssignProcessToJobObject(handle, child.as_raw_handle() as HANDLE) };
            (limited != 0 && assigned != 0).then_some(job)
        }
    }

    impl Drop for Job {
        fn drop(&mut self) {
            // SAFETY: `self.0` is the job handle this value owns and is closed exactly once.
            unsafe { CloseHandle(self.0 as HANDLE) };
        }
    }
}
