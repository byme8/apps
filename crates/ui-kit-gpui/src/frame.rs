use std::io;

use gpui::{App, Subscription, Window};

use crate::theme::{self, ModeKind};

#[cfg(target_os = "windows")]
pub fn apply(window: &Window, mode: ModeKind) -> io::Result<()> {
    use raw_window_handle::{HasWindowHandle, RawWindowHandle};
    use windows::Win32::Foundation::HWND;
    use windows::Win32::Graphics::Dwm::{DWMWA_USE_IMMERSIVE_DARK_MODE, DwmSetWindowAttribute};
    use windows::core::BOOL;

    let handle =
        HasWindowHandle::window_handle(window).map_err(|e| io::Error::other(format!("{e:?}")))?;
    let RawWindowHandle::Win32(win32) = handle.as_raw() else {
        return Err(io::Error::other("not a Win32 window"));
    };
    let hwnd = HWND(win32.hwnd.get() as *mut _);
    let dark: BOOL = (mode == ModeKind::Dark).into();
    // SAFETY: `hwnd` is the live window gpui handed out for `window`, and the attribute value is a BOOL of the size passed.
    unsafe {
        DwmSetWindowAttribute(
            hwnd,
            DWMWA_USE_IMMERSIVE_DARK_MODE,
            &dark as *const BOOL as *const _,
            size_of::<BOOL>() as u32,
        )
    }
    .map_err(io::Error::other)
}

#[cfg(not(target_os = "windows"))]
pub fn apply(_window: &Window, _mode: ModeKind) -> io::Result<()> {
    Ok(())
}

pub fn sync_all(cx: &mut App) {
    cx.defer(|cx| {
        let mode = theme::mode();
        for handle in cx.windows() {
            let _ = handle.update(cx, |_, window, _| apply(window, mode));
        }
    });
}

pub fn follow(window: &Window, cx: &mut App) -> Subscription {
    let system = theme::follow_system(window, cx);
    let _ = apply(window, theme::mode());
    // WORKAROUND: gpui rewrites the frame's dark-mode attribute from the system setting right after notifying appearance observers, so the override is re-applied on the next frame.
    let frame = window.observe_window_appearance(|window, _| {
        window.on_next_frame(|window, _| {
            let _ = apply(window, theme::mode());
        });
    });
    Subscription::join(system, frame)
}
