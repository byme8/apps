use std::cell::{Cell, RefCell};
use std::rc::Rc;
use std::sync::atomic::{AtomicU32, Ordering};

use windows::Win32::Foundation::{HWND, LPARAM, LRESULT, POINT, WPARAM};
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::UI::Shell::{
    NIF_ICON, NIF_MESSAGE, NIF_TIP, NIM_ADD, NIM_DELETE, NIM_MODIFY, NOTIFY_ICON_MESSAGE,
    NOTIFYICONDATAW, Shell_NotifyIconW,
};
use windows::Win32::UI::WindowsAndMessaging::{
    AppendMenuW, CreatePopupMenu, CreateWindowExW, DefWindowProcW, DestroyIcon, DestroyMenu,
    DestroyWindow, GWLP_USERDATA, GetCursorPos, GetWindowLongPtrW, HICON, MF_CHECKED, MF_GRAYED,
    MF_SEPARATOR, MF_STRING, PostMessageW, RegisterClassW, RegisterWindowMessageW,
    SetForegroundWindow, SetWindowLongPtrW, TPM_RETURNCMD, TPM_RIGHTBUTTON, TrackPopupMenu,
    WINDOW_EX_STYLE, WINDOW_STYLE, WM_APP, WM_CONTEXTMENU, WM_LBUTTONUP, WM_NULL, WM_RBUTTONUP,
    WNDCLASSW, WS_EX_TOOLWINDOW,
};
use windows::core::{HSTRING, w};

use super::tray_icon;
use crate::platform::{TrayAction, TrayIcon, TrayItem, TrayMenuEntry, TraySink};

const CALLBACK: u32 = WM_APP + 1;
const ICON_ID: u32 = 1;
static TASKBAR_CREATED: AtomicU32 = AtomicU32::new(0);

struct Shared {
    sink: TraySink,
    entries: RefCell<Vec<TrayMenuEntry>>,
    icon: Cell<Option<HICON>>,
    tip: RefCell<String>,
}

pub struct WinTray {
    window: HWND,
    shared: Rc<Shared>,
}

fn notify(window: HWND, shared: &Shared, message: NOTIFY_ICON_MESSAGE) {
    let mut data = NOTIFYICONDATAW {
        cbSize: size_of::<NOTIFYICONDATAW>() as u32,
        hWnd: window,
        uID: ICON_ID,
        uFlags: NIF_ICON | NIF_MESSAGE | NIF_TIP,
        uCallbackMessage: CALLBACK,
        hIcon: shared.icon.get().unwrap_or_default(),
        ..Default::default()
    };
    let tip: Vec<u16> = shared.tip.borrow().encode_utf16().collect();
    let length = tip.len().min(data.szTip.len() - 1);
    data.szTip[..length].copy_from_slice(&tip[..length]);
    // SAFETY: `data` is fully initialised with its size set.
    let _ = unsafe { Shell_NotifyIconW(message, &data) };
}

fn menu_label(text: &str) -> HSTRING {
    HSTRING::from(text.replace('&', "&&"))
}

fn show_menu(window: HWND, shared: &Shared) {
    let entries = shared.entries.borrow().clone();
    let mut actions = Vec::new();
    // SAFETY: the menu is created, shown modally and destroyed here; every string outlives its
    // AppendMenuW call.
    let chosen = unsafe {
        let Ok(menu) = CreatePopupMenu() else { return };
        for entry in &entries {
            let _ = match entry {
                TrayMenuEntry::Separator => AppendMenuW(menu, MF_SEPARATOR, 0, None),
                TrayMenuEntry::Label(text) => {
                    AppendMenuW(menu, MF_STRING | MF_GRAYED, 0, &menu_label(text))
                }
                TrayMenuEntry::Action {
                    action,
                    label,
                    enabled,
                    checked,
                } => {
                    actions.push(*action);
                    let mut flags = MF_STRING;
                    if !enabled {
                        flags |= MF_GRAYED;
                    }
                    if *checked {
                        flags |= MF_CHECKED;
                    }
                    AppendMenuW(menu, flags, actions.len(), &menu_label(label))
                }
            };
        }
        let mut cursor = POINT::default();
        let _ = GetCursorPos(&mut cursor);
        let _ = SetForegroundWindow(window);
        let flags = TPM_RETURNCMD | TPM_RIGHTBUTTON;
        let chosen = TrackPopupMenu(menu, flags, cursor.x, cursor.y, None, window, None);
        let _ = PostMessageW(Some(window), WM_NULL, WPARAM(0), LPARAM(0));
        let _ = DestroyMenu(menu);
        chosen.0 as usize
    };
    if let Some(action) = chosen.checked_sub(1).and_then(|i| actions.get(i)) {
        (shared.sink)(*action);
    }
}

unsafe extern "system" fn window_proc(
    window: HWND,
    message: u32,
    wparam: WPARAM,
    lparam: LPARAM,
) -> LRESULT {
    // SAFETY: GWLP_USERDATA holds the `Rc<Shared>` pointer set by `WinTray::new`, cleared before
    // that Rc is released in `Drop`.
    let shared = unsafe { GetWindowLongPtrW(window, GWLP_USERDATA) } as *const Shared;
    if !shared.is_null() {
        // SAFETY: see above; the pointee lives while the pointer is stored.
        let shared = unsafe { &*shared };
        if message == CALLBACK {
            let event = (lparam.0 & 0xFFFF) as u32;
            if matches!(event, WM_LBUTTONUP | WM_RBUTTONUP | WM_CONTEXTMENU) {
                show_menu(window, shared);
            }
            return LRESULT(0);
        }
        if message != 0 && message == TASKBAR_CREATED.load(Ordering::Relaxed) {
            notify(window, shared, NIM_ADD);
        }
    }
    // SAFETY: default handling for every other message.
    unsafe { DefWindowProcW(window, message, wparam, lparam) }
}

impl WinTray {
    pub fn new(on_action: TraySink) -> Self {
        let shared = Rc::new(Shared {
            sink: on_action,
            entries: RefCell::new(Vec::new()),
            icon: Cell::new(None),
            tip: RefCell::new("Whisper".into()),
        });
        // SAFETY: registers a class with a static window procedure and creates a hidden window on
        // the main thread, whose message loop gpui runs; the shared pointer is cleared in Drop.
        let window = unsafe {
            TASKBAR_CREATED.store(
                RegisterWindowMessageW(w!("TaskbarCreated")),
                Ordering::Relaxed,
            );
            let instance = GetModuleHandleW(None).unwrap_or_default().into();
            let class = WNDCLASSW {
                lpfnWndProc: Some(window_proc),
                hInstance: instance,
                lpszClassName: w!("AWhisperTray"),
                ..Default::default()
            };
            RegisterClassW(&class);
            let window = CreateWindowExW(
                WS_EX_TOOLWINDOW,
                w!("AWhisperTray"),
                w!("Whisper"),
                WINDOW_STYLE(0),
                0,
                0,
                0,
                0,
                None,
                None,
                Some(instance),
                None,
            )
            .expect("the tray window is created");
            SetWindowLongPtrW(window, GWLP_USERDATA, Rc::as_ptr(&shared) as isize);
            window
        };
        let mut tray = WinTray { window, shared };
        tray.shared.icon.set(tray_icon::create(TrayIcon::Idle));
        notify(tray.window, &tray.shared, NIM_ADD);
        tray
    }
}

impl TrayItem for WinTray {
    fn set_icon(&mut self, icon: TrayIcon, tooltip: &str) {
        let previous = self.shared.icon.replace(tray_icon::create(icon));
        *self.shared.tip.borrow_mut() = tooltip.to_owned();
        notify(self.window, &self.shared, NIM_MODIFY);
        if let Some(previous) = previous {
            // SAFETY: the icon was created by `tray_icon::create` and is no longer shown.
            let _ = unsafe { DestroyIcon(previous) };
        }
    }

    fn set_menu(&mut self, entries: &[TrayMenuEntry]) {
        *self.shared.entries.borrow_mut() = entries.to_vec();
    }
}

impl Drop for WinTray {
    fn drop(&mut self) {
        notify(self.window, &self.shared, NIM_DELETE);
        // SAFETY: the window and icon belong to this tray; the shared pointer is cleared first.
        unsafe {
            SetWindowLongPtrW(self.window, GWLP_USERDATA, 0);
            let _ = DestroyWindow(self.window);
            if let Some(icon) = self.shared.icon.take() {
                let _ = DestroyIcon(icon);
            }
        }
    }
}
