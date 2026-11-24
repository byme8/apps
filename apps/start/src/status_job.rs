#[cfg(target_os = "windows")]
mod imp {
    use std::ffi::c_void;
    use std::os::windows::io::AsRawHandle;
    use std::process::Child;

    use windows::Win32::Foundation::{CloseHandle, HANDLE};
    use windows::Win32::System::JobObjects::{
        AssignProcessToJobObject, CreateJobObjectW, JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE,
        JOBOBJECT_EXTENDED_LIMIT_INFORMATION, JobObjectExtendedLimitInformation,
        SetInformationJobObject, TerminateJobObject,
    };
    use windows::core::PCWSTR;

    pub struct Job(HANDLE);

    unsafe impl Send for Job {}
    unsafe impl Sync for Job {}

    impl Job {
        pub fn new() -> Result<Self, String> {
            let job =
                Self(unsafe { CreateJobObjectW(None, PCWSTR::null()) }.map_err(|e| e.to_string())?);
            let mut info = JOBOBJECT_EXTENDED_LIMIT_INFORMATION::default();
            info.BasicLimitInformation.LimitFlags = JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE;
            unsafe {
                SetInformationJobObject(
                    job.0,
                    JobObjectExtendedLimitInformation,
                    &info as *const _ as *const c_void,
                    size_of::<JOBOBJECT_EXTENDED_LIMIT_INFORMATION>() as u32,
                )
            }
            .map_err(|e| e.to_string())?;
            Ok(job)
        }

        pub fn assign(&self, child: &Child) -> Result<(), String> {
            unsafe { AssignProcessToJobObject(self.0, HANDLE(child.as_raw_handle())) }
                .map_err(|e| e.to_string())
        }

        pub fn terminate(&self) {
            unsafe { TerminateJobObject(self.0, 1) }.ok();
        }
    }

    impl Drop for Job {
        fn drop(&mut self) {
            unsafe { CloseHandle(self.0) }.ok();
        }
    }
}

#[cfg(unix)]
mod imp {
    use std::process::Child;
    use std::sync::atomic::{AtomicI32, Ordering};

    pub struct Job(AtomicI32);

    impl Job {
        pub fn new() -> Result<Self, String> {
            Ok(Self(AtomicI32::new(0)))
        }

        pub fn assign(&self, child: &Child) -> Result<(), String> {
            self.0.store(child.id() as i32, Ordering::SeqCst);
            Ok(())
        }

        pub fn terminate(&self) {
            let pgid = self.0.swap(0, Ordering::SeqCst);
            if pgid > 0 {
                // SAFETY: pgid is the process group created via process_group(0).
                unsafe {
                    libc::killpg(pgid, libc::SIGKILL);
                }
            }
        }
    }
}

pub use imp::Job;
