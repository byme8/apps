use gpui::Window;
use raw_window_handle::{HasWindowHandle, RawWindowHandle};
use windows::Win32::Foundation::{HWND, POINT, RECT};
use windows::Win32::Graphics::Gdi::{
    GetMonitorInfoW, MONITOR_DEFAULTTOPRIMARY, MONITORINFO, MonitorFromPoint,
};
use windows::Win32::System::Threading::{AttachThreadInput, GetCurrentThreadId};
use windows::Win32::UI::HiDpi::GetDpiForWindow;
use windows::Win32::UI::Input::KeyboardAndMouse::{
    GetAsyncKeyState, INPUT, INPUT_0, INPUT_KEYBOARD, KEYBD_EVENT_FLAGS, KEYBDINPUT,
    KEYEVENTF_KEYUP, SendInput, SetFocus, VIRTUAL_KEY, VK_MENU, VK_NONAME,
};
use windows::Win32::UI::WindowsAndMessaging::{
    GetClientRect, GetCursorPos, GetForegroundWindow, GetWindowRect, GetWindowThreadProcessId,
    HWND_TOPMOST, IsWindowVisible, SW_HIDE, SWP_NOACTIVATE, SWP_NOSIZE, SWP_NOZORDER,
    SWP_SHOWWINDOW, SetForegroundWindow, SetWindowPos, ShowWindow,
};

use crate::theme::layout;

fn hwnd(window: &Window) -> Option<HWND> {
    match HasWindowHandle::window_handle(window).map(|h| h.as_raw()) {
        Ok(RawWindowHandle::Win32(h)) => Some(HWND(h.hwnd.get() as *mut _)),
        _ => None,
    }
}

pub fn is_shown(window: &Window) -> bool {
    // SAFETY: the HWND belongs to a live gpui window; both calls only read window state.
    hwnd(window)
        .is_some_and(|h| unsafe { IsWindowVisible(h).as_bool() && GetForegroundWindow() == h })
}

pub fn show(window: &Window) {
    let Some(h) = hwnd(window) else { return };
    let (x, y, w, ht) = centred_rect(h);
    // SAFETY: the HWND belongs to a live gpui window owned by this thread.
    unsafe {
        let _ = SetWindowPos(h, Some(HWND_TOPMOST), x, y, w, ht, SWP_SHOWWINDOW);
        if !take_foreground(h) && !take_foreground_attached(h) && !alt_down() {
            tap(VK_NONAME);
            take_foreground(h);
        }
        let _ = SetFocus(Some(h));
    }
}

fn take_foreground(h: HWND) -> bool {
    // SAFETY: the HWND belongs to a live gpui window; both calls only act on window state.
    unsafe { SetForegroundWindow(h).as_bool() && GetForegroundWindow() == h }
}

fn take_foreground_attached(h: HWND) -> bool {
    // SAFETY: both thread ids come from the system; the attachment is undone before returning.
    unsafe {
        let theirs = GetWindowThreadProcessId(GetForegroundWindow(), None);
        let ours = GetCurrentThreadId();
        if theirs == 0 || theirs == ours || !AttachThreadInput(ours, theirs, true).as_bool() {
            return false;
        }
        let taken = take_foreground(h);
        let _ = AttachThreadInput(ours, theirs, false);
        taken
    }
}

fn alt_down() -> bool {
    // SAFETY: reads the physical key state only.
    unsafe { GetAsyncKeyState(i32::from(VK_MENU.0)) < 0 }
}

pub fn tap(unmapped_key: VIRTUAL_KEY) {
    let key = |flags| INPUT {
        r#type: INPUT_KEYBOARD,
        Anonymous: INPUT_0 {
            ki: KEYBDINPUT {
                wVk: unmapped_key,
                dwFlags: flags,
                ..Default::default()
            },
        },
    };
    let inputs = [key(KEYBD_EVENT_FLAGS(0)), key(KEYEVENTF_KEYUP)];
    // SAFETY: `inputs` outlives the call and the size argument matches the element type.
    unsafe { SendInput(&inputs, size_of::<INPUT>() as i32) };
}

pub fn hide(window: &Window) {
    let Some(h) = hwnd(window) else { return };
    // SAFETY: the HWND belongs to a live gpui window owned by this thread.
    unsafe {
        let _ = ShowWindow(h, SW_HIDE);
    }
}

pub fn dismiss(window: &Window) {
    hide(window);
}

pub fn keep_out_of_dock() {}

fn move_hidden_to_cursor_monitor_before_measuring_dpi_rescale(h: HWND) -> RECT {
    let mut cursor = POINT::default();
    let mut info = MONITORINFO {
        cbSize: size_of::<MONITORINFO>() as u32,
        ..Default::default()
    };
    // SAFETY: the HWND belongs to a live gpui window owned by this thread; every out-pointer
    // refers to a local that lives across its call, and `info.cbSize` is set as required.
    unsafe {
        let _ = GetCursorPos(&mut cursor);
        let monitor = MonitorFromPoint(cursor, MONITOR_DEFAULTTOPRIMARY);
        let _ = GetMonitorInfoW(monitor, &mut info);
        let work = info.rcWork;
        let flags = SWP_NOSIZE | SWP_NOZORDER | SWP_NOACTIVATE;
        let _ = SetWindowPos(h, None, work.left, work.top, 0, 0, flags);
    }
    info.rcWork
}

fn centred_rect(h: HWND) -> (i32, i32, i32, i32) {
    let work = move_hidden_to_cursor_monitor_before_measuring_dpi_rescale(h);
    let mut outer = RECT::default();
    let mut client = RECT::default();
    // SAFETY: the HWND belongs to a live gpui window; the out-pointers refer to live locals.
    let dpi = unsafe {
        let _ = GetWindowRect(h, &mut outer);
        let _ = GetClientRect(h, &mut client);
        GetDpiForWindow(h)
    };
    let scale = if dpi == 0 { 1.0 } else { dpi as f32 / 96.0 };
    let frame_w = (outer.right - outer.left) - (client.right - client.left);
    let frame_h = (outer.bottom - outer.top) - (client.bottom - client.top);
    let w = (layout::WINDOW_WIDTH * scale).round() as i32 + frame_w;
    let ht = (layout::WINDOW_HEIGHT * scale).round() as i32 + frame_h;
    (
        work.left + (work.right - work.left - w) / 2,
        work.top + (work.bottom - work.top - ht) / 2,
        w,
        ht,
    )
}
