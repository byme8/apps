use std::sync::OnceLock;
use std::sync::atomic::{AtomicBool, Ordering};

use windows::Win32::Foundation::{LPARAM, LRESULT, WPARAM};
use windows::Win32::UI::Input::KeyboardAndMouse::{
    GetAsyncKeyState, VIRTUAL_KEY, VK_CONTROL, VK_LWIN, VK_MENU, VK_RWIN, VK_SHIFT,
};
use windows::Win32::UI::WindowsAndMessaging::{
    CallNextHookEx, HC_ACTION, HHOOK, KBDLLHOOKSTRUCT, LLKHF_INJECTED, SetWindowsHookExW,
    UnhookWindowsHookEx, WH_KEYBOARD_LL, WM_KEYDOWN, WM_SYSKEYDOWN,
};

const START_MENU_MASK_KEY: VIRTUAL_KEY = VIRTUAL_KEY(0xE8);

static PRESSES: OnceLock<flume::Sender<()>> = OnceLock::new();
static HELD: AtomicBool = AtomicBool::new(false);
static ALONE: AtomicBool = AtomicBool::new(false);

pub struct WinKeyHook(HHOOK);

impl WinKeyHook {
    pub fn install(presses: &flume::Sender<()>) -> Result<Self, String> {
        let _ = PRESSES.set(presses.clone());
        HELD.store(false, Ordering::Relaxed);
        ALONE.store(false, Ordering::Relaxed);
        // SAFETY: `on_key` is a static function, and the installing thread pumps messages for as
        // long as the hook lives.
        unsafe { SetWindowsHookExW(WH_KEYBOARD_LL, Some(on_key), None, 0) }
            .map(Self)
            .map_err(|e| e.message())
    }
}

impl Drop for WinKeyHook {
    fn drop(&mut self) {
        // SAFETY: the handle came from SetWindowsHookExW and is removed once.
        let _ = unsafe { UnhookWindowsHookEx(self.0) };
    }
}

pub fn is_win(key: u32) -> bool {
    key == u32::from(VK_LWIN.0) || key == u32::from(VK_RWIN.0)
}

fn other_modifier_down() -> bool {
    [VK_CONTROL, VK_MENU, VK_SHIFT]
        .into_iter()
        // SAFETY: reads the physical key state only.
        .any(|key| unsafe { GetAsyncKeyState(i32::from(key.0)) } < 0)
}

fn track(key: u32, down: bool) -> bool {
    if down && is_win(key) {
        if !HELD.swap(true, Ordering::Relaxed) {
            ALONE.store(!other_modifier_down(), Ordering::Relaxed);
        }
        return false;
    }
    if down {
        ALONE.store(false, Ordering::Relaxed);
        return false;
    }
    if !is_win(key) {
        return false;
    }
    HELD.store(false, Ordering::Relaxed);
    ALONE.swap(false, Ordering::Relaxed)
}

unsafe extern "system" fn on_key(code: i32, wparam: WPARAM, lparam: LPARAM) -> LRESULT {
    if code == HC_ACTION as i32 {
        // SAFETY: for HC_ACTION the system passes a valid KBDLLHOOKSTRUCT in `lparam`.
        let event = unsafe { &*(lparam.0 as *const KBDLLHOOKSTRUCT) };
        let down = matches!(wparam.0 as u32, WM_KEYDOWN | WM_SYSKEYDOWN);
        let typed = event.flags.0 & LLKHF_INJECTED.0 == 0;
        if typed && track(event.vkCode, down) {
            crate::window_ctl::tap(START_MENU_MASK_KEY);
            if let Some(presses) = PRESSES.get() {
                let _ = presses.send(());
            }
        }
    }
    // SAFETY: forwards the unchanged event to the next hook, as the hook contract requires.
    unsafe { CallNextHookEx(None, code, wparam, lparam) }
}
