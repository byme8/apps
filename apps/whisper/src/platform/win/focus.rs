use std::path::Path;

use windows::Win32::Foundation::{CloseHandle, HWND};
use windows::Win32::System::Threading::{
    OpenProcess, PROCESS_NAME_WIN32, PROCESS_QUERY_LIMITED_INFORMATION, QueryFullProcessImageNameW,
};
use windows::Win32::UI::WindowsAndMessaging::{
    GUITHREADINFO, GetClassNameW, GetForegroundWindow, GetGUIThreadInfo, GetWindowThreadProcessId,
};
use windows::core::PWSTR;

use crate::platform::{FocusProbe, FocusedElement};

fn process_name(pid: u32) -> Option<String> {
    // SAFETY: opens a query-only handle that is closed before returning; `buffer` and `size`
    // are valid for the call.
    unsafe {
        let process = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, false, pid).ok()?;
        let mut buffer = [0u16; 1024];
        let mut size = buffer.len() as u32;
        let queried = QueryFullProcessImageNameW(
            process,
            PROCESS_NAME_WIN32,
            PWSTR(buffer.as_mut_ptr()),
            &mut size,
        );
        let _ = CloseHandle(process);
        queried.ok()?;
        let path = String::from_utf16_lossy(&buffer[..size as usize]);
        Path::new(&path)
            .file_stem()
            .map(|stem| stem.to_string_lossy().into_owned())
    }
}

fn class_name(window: HWND) -> Option<String> {
    let mut buffer = [0u16; 256];
    // SAFETY: `buffer` is a valid output buffer for the call.
    let length = unsafe { GetClassNameW(window, &mut buffer) };
    (length > 0).then(|| String::from_utf16_lossy(&buffer[..length as usize]))
}

#[derive(Default)]
pub struct WinFocusProbe {}

impl WinFocusProbe {
    pub fn new() -> Self {
        Self::default()
    }
}

impl FocusProbe for WinFocusProbe {
    fn focused_element(&self) -> FocusedElement {
        // SAFETY: GetForegroundWindow has no preconditions.
        let foreground = unsafe { GetForegroundWindow() };
        if foreground.is_invalid() {
            return FocusedElement::None;
        }
        let mut pid = 0;
        // SAFETY: `foreground` is a window handle and `pid` a valid out-pointer.
        let thread = unsafe { GetWindowThreadProcessId(foreground, Some(&mut pid)) };
        let mut info = GUITHREADINFO {
            cbSize: size_of::<GUITHREADINFO>() as u32,
            ..Default::default()
        };
        // SAFETY: `info` has its size set and is a valid out-pointer.
        let known = unsafe { GetGUIThreadInfo(thread, &mut info) }.is_ok();
        let focus = if known && !info.hwndFocus.is_invalid() {
            info.hwndFocus
        } else {
            foreground
        };
        FocusedElement::Element {
            app: process_name(pid),
            role: class_name(focus),
            editable: known && !info.hwndCaret.is_invalid(),
        }
    }

    fn secure_input_enabled(&self) -> bool {
        false
    }
}
