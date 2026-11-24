#[cfg(target_os = "windows")]
use std::time::{Duration, Instant};

use raw_window_handle::HasWindowHandle;
#[cfg(target_os = "windows")]
use raw_window_handle::RawWindowHandle;
#[cfg(target_os = "windows")]
use windows::Win32::Foundation::{
    CloseHandle, ERROR_CANCELLED, HANDLE, HWND, LPARAM, WAIT_OBJECT_0, WAIT_TIMEOUT,
};
#[cfg(target_os = "windows")]
use windows::Win32::Security::{GetTokenInformation, TOKEN_ELEVATION, TOKEN_QUERY, TokenElevation};
#[cfg(target_os = "windows")]
use windows::Win32::System::Com::{
    COINIT_APARTMENTTHREADED, COINIT_DISABLE_OLE1DDE, CoInitializeEx,
};
#[cfg(target_os = "windows")]
use windows::Win32::System::Threading::{
    GetCurrentProcess, GetProcessId, OpenProcessToken, WaitForSingleObject,
};
#[cfg(target_os = "windows")]
use windows::Win32::UI::Shell::{
    SEE_MASK_NOASYNC, SEE_MASK_NOCLOSEPROCESS, SHELLEXECUTEINFOW, ShellExecuteExW,
};
#[cfg(target_os = "windows")]
use windows::Win32::UI::WindowsAndMessaging::{
    EnumWindows, GetWindowThreadProcessId, IsWindowVisible,
};
#[cfg(target_os = "windows")]
use windows::core::{BOOL, HSTRING, PCWSTR, w};

use crate::end_task::sentence_part;

#[cfg(target_os = "windows")]
const SHOW_NORMAL: i32 = 1;
#[cfg(target_os = "windows")]
const WINDOW_WAIT_MS: u32 = 10_000;
#[cfg(target_os = "windows")]
const WINDOW_CHECK: Duration = Duration::from_millis(100);
#[cfg(target_os = "windows")]
const NEW_INSTANCE_CLOSED: &str = "the new instance closed";

pub enum Launch {
    Started,
    Declined,
}

#[cfg(target_os = "windows")]
pub fn is_elevated() -> bool {
    let mut token = HANDLE::default();
    // SAFETY: the pseudo-handle of the current process is always valid; `token` is a valid out-pointer.
    if unsafe { OpenProcessToken(GetCurrentProcess(), TOKEN_QUERY, &mut token) }.is_err() {
        return false;
    }
    let mut elevation = TOKEN_ELEVATION::default();
    let mut written = 0u32;
    // SAFETY: `elevation` is writable for its size and `token` is open for query.
    let read = unsafe {
        GetTokenInformation(
            token,
            TokenElevation,
            Some((&raw mut elevation).cast()),
            size_of::<TOKEN_ELEVATION>() as u32,
            &mut written,
        )
    };
    // SAFETY: `token` came from OpenProcessToken and is closed once.
    let _ = unsafe { CloseHandle(token) };
    read.is_ok() && elevation.TokenIsElevated != 0
}

#[cfg(not(target_os = "windows"))]
pub fn is_elevated() -> bool {
    // SAFETY: geteuid has no preconditions.
    unsafe { libc::geteuid() == 0 }
}

pub fn owner(window: &impl HasWindowHandle) -> isize {
    #[cfg(target_os = "windows")]
    match window.window_handle().map(|h| h.as_raw()) {
        Ok(RawWindowHandle::Win32(h)) => h.hwnd.get(),
        _ => 0,
    }
    #[cfg(not(target_os = "windows"))]
    {
        let _ = window;
        0
    }
}

#[cfg(target_os = "windows")]
pub fn restart_elevated(owner: isize) -> Result<Launch, String> {
    let exe = std::env::current_exe().map_err(|e| sentence_part(&e.to_string()))?;
    let exe = HSTRING::from(exe.as_os_str());
    let directory = std::env::current_dir()
        .map(|d| HSTRING::from(d.as_os_str()))
        .unwrap_or_default();
    // SAFETY: ShellExecuteEx asks for COM on the calling thread; this thread is dedicated to the launch.
    let _ = unsafe { CoInitializeEx(None, COINIT_APARTMENTTHREADED | COINIT_DISABLE_OLE1DDE) };
    let mut info = SHELLEXECUTEINFOW {
        cbSize: size_of::<SHELLEXECUTEINFOW>() as u32,
        fMask: SEE_MASK_NOCLOSEPROCESS | SEE_MASK_NOASYNC,
        hwnd: HWND(owner as *mut _),
        lpVerb: w!("runas"),
        lpFile: PCWSTR(exe.as_ptr()),
        lpDirectory: if directory.is_empty() {
            PCWSTR::null()
        } else {
            PCWSTR(directory.as_ptr())
        },
        nShow: SHOW_NORMAL,
        ..Default::default()
    };
    // SAFETY: `info` is fully initialised and the strings it points to outlive the call.
    if let Err(e) = unsafe { ShellExecuteExW(&mut info) } {
        if e.code() == ERROR_CANCELLED.to_hresult() {
            return Ok(Launch::Declined);
        }
        return Err(sentence_part(&e.message()));
    }
    if info.hProcess.is_invalid() {
        return Ok(Launch::Started);
    }
    let opened = await_window(info.hProcess);
    // SAFETY: SEE_MASK_NOCLOSEPROCESS handed this thread the new process's handle; it is closed once.
    let _ = unsafe { CloseHandle(info.hProcess) };
    opened.map(|()| Launch::Started)
}

#[cfg(not(target_os = "windows"))]
pub fn restart_elevated(_owner: isize) -> Result<Launch, String> {
    let exe = std::env::current_exe().map_err(|e| sentence_part(&e.to_string()))?;
    let escaped = exe.display().to_string().replace('\'', "'\\''");
    let script =
        format!("do shell script \"'{escaped}' >/dev/null 2>&1 &\" with administrator privileges");
    let output = std::process::Command::new("osascript")
        .arg("-e")
        .arg(&script)
        .output()
        .map_err(|e| sentence_part(&e.to_string()))?;
    if output.status.success() {
        return Ok(Launch::Started);
    }
    let stderr = String::from_utf8_lossy(&output.stderr);
    if stderr.contains("-128") || stderr.to_lowercase().contains("cancel") {
        return Ok(Launch::Declined);
    }
    Err(sentence_part(&stderr))
}

#[cfg(target_os = "windows")]
fn await_window(process: HANDLE) -> Result<(), String> {
    let deadline = Instant::now() + Duration::from_millis(WINDOW_WAIT_MS.into());
    // SAFETY: `process` is a live process handle owned by the caller.
    let pid = unsafe { GetProcessId(process) };
    loop {
        if pid != 0 && has_visible_window(pid) {
            return Ok(());
        }
        let left = deadline.saturating_duration_since(Instant::now());
        let step = left.min(WINDOW_CHECK);
        // SAFETY: as above.
        let waited = unsafe { WaitForSingleObject(process, step.as_millis() as u32) };
        if waited == WAIT_OBJECT_0 {
            return Err(NEW_INSTANCE_CLOSED.into());
        }
        if left.is_zero() {
            return Ok(());
        }
        if waited != WAIT_TIMEOUT {
            std::thread::sleep(step);
        }
    }
}

#[cfg(target_os = "windows")]
fn has_visible_window(pid: u32) -> bool {
    let mut search = (pid, false);
    // SAFETY: `search` outlives the enumeration, which runs synchronously on this thread.
    let _ = unsafe { EnumWindows(Some(match_window), LPARAM((&raw mut search) as isize)) };
    search.1
}

#[cfg(target_os = "windows")]
unsafe extern "system" fn match_window(hwnd: HWND, search: LPARAM) -> BOOL {
    // SAFETY: `search` is the `(u32, bool)` passed by has_visible_window for this enumeration.
    let search = unsafe { &mut *(search.0 as *mut (u32, bool)) };
    let mut pid = 0u32;
    // SAFETY: `pid` is a valid out-pointer; `hwnd` comes from the enumeration.
    unsafe { GetWindowThreadProcessId(hwnd, Some(&mut pid)) };
    // SAFETY: `hwnd` comes from the enumeration.
    if pid == search.0 && unsafe { IsWindowVisible(hwnd) }.as_bool() {
        search.1 = true;
        return false.into();
    }
    true.into()
}
