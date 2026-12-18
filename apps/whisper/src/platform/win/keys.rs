use std::sync::mpsc;
use std::thread::{self, JoinHandle};
use std::time::Instant;

use windows::Win32::Foundation::{LPARAM, LRESULT, WPARAM};
use windows::Win32::System::Threading::GetCurrentThreadId;
use windows::Win32::UI::WindowsAndMessaging::{
    CallNextHookEx, DispatchMessageW, GetMessageW, HC_ACTION, KBDLLHOOKSTRUCT, KillTimer,
    LLKHF_INJECTED, LLMHF_INJECTED, MSG, MSLLHOOKSTRUCT, PM_NOREMOVE, PeekMessageW,
    PostThreadMessageW, SetTimer, SetWindowsHookExW, UnhookWindowsHookEx, WH_KEYBOARD_LL,
    WH_MOUSE_LL, WM_KEYDOWN, WM_LBUTTONDOWN, WM_MBUTTONDOWN, WM_QUIT, WM_RBUTTONDOWN,
    WM_SYSKEYDOWN, WM_TIMER, WM_XBUTTONDOWN,
};

use super::key_state::{self, HookState, physical_modifiers, with_state};
use crate::input::{KeyEvent, Modifiers};
use crate::platform::{KeyObserver, KeySink, PlatformError};

const ALTGR_FAKE_LEFT_CONTROL_SCAN: u32 = 0x21D;
const RECONCILE_INTERVAL_MS: u32 = 250;

unsafe extern "system" fn on_key(code: i32, wparam: WPARAM, lparam: LPARAM) -> LRESULT {
    if code == HC_ACTION as i32 {
        // SAFETY: for HC_ACTION the system passes a valid KBDLLHOOKSTRUCT in `lparam`.
        let event = unsafe { &*(lparam.0 as *const KBDLLHOOKSTRUCT) };
        let typed = event.flags.0 & LLKHF_INJECTED.0 == 0;
        if typed && event.scanCode != ALTGR_FAKE_LEFT_CONTROL_SCAN {
            let down = matches!(wparam.0 as u32, WM_KEYDOWN | WM_SYSKEYDOWN);
            with_state(|state| state.key(event.vkCode, down));
        }
    }
    // SAFETY: forwards the unchanged event to the next hook, as the hook contract requires.
    unsafe { CallNextHookEx(None, code, wparam, lparam) }
}

unsafe extern "system" fn on_mouse(code: i32, wparam: WPARAM, lparam: LPARAM) -> LRESULT {
    if code == HC_ACTION as i32 {
        // SAFETY: for HC_ACTION the system passes a valid MSLLHOOKSTRUCT in `lparam`.
        let event = unsafe { &*(lparam.0 as *const MSLLHOOKSTRUCT) };
        let typed = event.flags & LLMHF_INJECTED == 0;
        let press = matches!(
            wparam.0 as u32,
            WM_LBUTTONDOWN | WM_RBUTTONDOWN | WM_MBUTTONDOWN | WM_XBUTTONDOWN
        );
        if typed && press {
            with_state(|state| (state.sink)(KeyEvent::PointerDown { at: Instant::now() }));
        }
    }
    // SAFETY: forwards the unchanged event to the next hook, as the hook contract requires.
    unsafe { CallNextHookEx(None, code, wparam, lparam) }
}

fn run_hooks(ready: mpsc::Sender<Result<u32, PlatformError>>) {
    // SAFETY: both procedures are static functions and this thread pumps messages below for as
    // long as the hooks live.
    let hooks = unsafe {
        (
            SetWindowsHookExW(WH_KEYBOARD_LL, Some(on_key), None, 0),
            SetWindowsHookExW(WH_MOUSE_LL, Some(on_mouse), None, 0),
        )
    };
    let (keyboard, mouse) = match hooks {
        (Ok(keyboard), Ok(mouse)) => (keyboard, mouse),
        (keyboard, mouse) => {
            for hook in [keyboard.ok(), mouse.ok()].into_iter().flatten() {
                // SAFETY: the handle came from SetWindowsHookExW and is removed once.
                let _ = unsafe { UnhookWindowsHookEx(hook) };
            }
            let error = PlatformError("the keyboard hook could not be installed".into());
            let _ = ready.send(Err(error));
            return;
        }
    };
    let mut message = MSG::default();
    // SAFETY: PeekMessageW creates this thread's message queue so a WM_QUIT posted right after
    // `ready` is not lost; SetTimer with no window posts WM_TIMER to this thread's queue.
    let timer = unsafe {
        let _ = PeekMessageW(&mut message, None, 0, 0, PM_NOREMOVE);
        SetTimer(None, 0, RECONCILE_INTERVAL_MS, None)
    };
    // SAFETY: GetCurrentThreadId has no preconditions.
    let _ = ready.send(Ok(unsafe { GetCurrentThreadId() }));
    // SAFETY: `message` is a valid out-pointer; GetMessageW returns 0 on WM_QUIT and -1 on error.
    while unsafe { GetMessageW(&mut message, None, 0, 0) }.0 > 0 {
        if message.message == WM_TIMER {
            with_state(HookState::refresh);
        } else {
            // SAFETY: dispatching a message this thread just received.
            unsafe { DispatchMessageW(&message) };
        }
    }
    // SAFETY: the timer and both hooks were created on this thread and are removed once.
    unsafe {
        let _ = KillTimer(None, timer);
        for hook in [keyboard, mouse] {
            let _ = UnhookWindowsHookEx(hook);
        }
    }
}

struct Worker {
    thread_id: u32,
    thread: JoinHandle<()>,
}

fn spawn_worker() -> Result<Worker, PlatformError> {
    let (ready_tx, ready_rx) = mpsc::channel();
    let thread = thread::Builder::new()
        .name("key-hook".into())
        .spawn(move || run_hooks(ready_tx))
        .map_err(|error| PlatformError(format!("key hook thread: {error}")))?;
    let started = ready_rx.recv().unwrap_or_else(|_| {
        Err(PlatformError(
            "the key hook thread exited before starting".into(),
        ))
    });
    match started {
        Ok(thread_id) => Ok(Worker { thread_id, thread }),
        Err(error) => {
            let _ = thread.join();
            Err(error)
        }
    }
}

#[derive(Default)]
pub struct WinKeyObserver {
    worker: Option<Worker>,
}

impl WinKeyObserver {
    pub fn new() -> Self {
        Self::default()
    }
}

impl Drop for WinKeyObserver {
    fn drop(&mut self) {
        self.stop();
    }
}

impl KeyObserver for WinKeyObserver {
    fn start(&mut self, sink: KeySink) -> Result<(), PlatformError> {
        self.stop();
        key_state::install(Some(sink));
        let worker = spawn_worker().inspect_err(|_| key_state::install(None))?;
        self.worker = Some(worker);
        Ok(())
    }

    fn stop(&mut self) {
        if let Some(worker) = self.worker.take() {
            // SAFETY: posting WM_QUIT to the hook thread this observer started.
            let posted =
                unsafe { PostThreadMessageW(worker.thread_id, WM_QUIT, WPARAM(0), LPARAM(0)) };
            if posted.is_ok() {
                let _ = worker.thread.join();
            }
        }
        key_state::install(None);
    }

    fn is_running(&self) -> bool {
        self.worker
            .as_ref()
            .is_some_and(|worker| !worker.thread.is_finished())
    }

    fn current_modifiers(&self) -> Modifiers {
        physical_modifiers()
    }
}
