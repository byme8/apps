#[cfg(target_os = "windows")]
use windows::Win32::Foundation::{CloseHandle, ERROR_INVALID_PARAMETER};
#[cfg(target_os = "windows")]
use windows::Win32::System::Threading::{
    GetExitCodeProcess, OpenProcess, PROCESS_QUERY_LIMITED_INFORMATION,
};

#[cfg(target_os = "windows")]
const STILL_ACTIVE: u32 = 259;

#[cfg(target_os = "windows")]
pub fn is_running(pid: u32) -> bool {
    // SAFETY: the handle is opened for query only, used for one call and closed once.
    unsafe {
        match OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, false, pid) {
            Ok(h) => {
                let mut code = 0u32;
                let live = GetExitCodeProcess(h, &mut code).is_err() || code == STILL_ACTIVE;
                let _ = CloseHandle(h);
                live
            }
            Err(e) => e.code() != ERROR_INVALID_PARAMETER.to_hresult(),
        }
    }
}

#[cfg(not(target_os = "windows"))]
pub fn is_running(pid: u32) -> bool {
    pid == 0
        // SAFETY: signal 0 only checks whether the process exists.
        || unsafe { libc::kill(pid as libc::pid_t, 0) } == 0
        || std::io::Error::last_os_error().raw_os_error() == Some(libc::EPERM)
}
