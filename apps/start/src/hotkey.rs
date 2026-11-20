use std::time::Duration;

use windows::Win32::Foundation::{LPARAM, WPARAM};
use windows::Win32::System::Threading::GetCurrentThreadId;
use windows::Win32::UI::Input::KeyboardAndMouse::{
    HOT_KEY_MODIFIERS, MOD_ALT, MOD_CONTROL, MOD_NOREPEAT, RegisterHotKey, UnregisterHotKey,
    VK_SPACE,
};
use windows::Win32::UI::WindowsAndMessaging::{
    GetMessageW, MSG, PM_NOREMOVE, PeekMessageW, PostThreadMessageW, WM_APP, WM_HOTKEY, WM_USER,
};

use crate::trigger::Trigger;
use crate::winkey::WinKeyHook;

const HOTKEY_ID: i32 = 1;
const SWITCH: u32 = WM_APP + 1;
const SWITCH_TIMEOUT: Duration = Duration::from_secs(2);

pub struct Hotkey {
    thread: u32,
    switched: flume::Receiver<Result<(), String>>,
}

pub struct Started {
    pub hotkey: Option<Hotkey>,
    pub presses: flume::Receiver<()>,
    pub error: Option<String>,
}

enum Registration {
    Keys,
    WinKey(#[allow(dead_code)] WinKeyHook),
}

impl Drop for Registration {
    fn drop(&mut self) {
        if matches!(self, Registration::Keys) {
            // SAFETY: removes the hotkey this thread registered under the same id.
            let _ = unsafe { UnregisterHotKey(None, HOTKEY_ID) };
        }
    }
}

fn register(trigger: Trigger, presses: &flume::Sender<()>) -> Result<Registration, String> {
    let failed = |e: String| {
        format!(
            "{} could not be registered as a hotkey (another app may hold it): {e}",
            trigger.label()
        )
    };
    let keys = |modifier: HOT_KEY_MODIFIERS| {
        // SAFETY: a null HWND binds the hotkey to this thread's message queue, which the
        // loop in `run` drains for the life of the thread.
        unsafe { RegisterHotKey(None, HOTKEY_ID, modifier | MOD_NOREPEAT, VK_SPACE.0 as u32) }
            .map(|()| Registration::Keys)
            .map_err(|e| failed(e.message()))
    };
    match trigger {
        Trigger::AltSpace => keys(MOD_ALT),
        Trigger::CtrlSpace => keys(MOD_CONTROL),
        Trigger::WinKey => WinKeyHook::install(presses)
            .map(Registration::WinKey)
            .map_err(failed),
    }
}

fn run(
    mut trigger: Trigger,
    presses: flume::Sender<()>,
    ready: flume::Sender<(u32, Option<String>)>,
    switched: flume::Sender<Result<(), String>>,
) {
    let mut msg = MSG::default();
    // SAFETY: `msg` is a valid, writable MSG; peeking creates this thread's message queue.
    let _ = unsafe { PeekMessageW(&mut msg, None, WM_USER, WM_USER, PM_NOREMOVE) };
    let first = register(trigger, &presses);
    // SAFETY: reads this thread's id only.
    let thread = unsafe { GetCurrentThreadId() };
    let _ = ready.send((thread, first.as_ref().err().cloned()));
    let mut active = first.ok();
    // SAFETY: `msg` is a valid, writable MSG for the duration of each call.
    while unsafe { GetMessageW(&mut msg, None, 0, 0) }.0 > 0 {
        if msg.message == WM_HOTKEY && msg.wParam.0 == HOTKEY_ID as usize {
            if presses.send(()).is_err() {
                break;
            }
        } else if msg.message == SWITCH {
            let next = Trigger::from_index(msg.wParam.0);
            drop(active.take());
            let result = match register(next, &presses) {
                Ok(registration) => {
                    active = Some(registration);
                    trigger = next;
                    Ok(())
                }
                Err(e) => {
                    active = register(trigger, &presses).ok();
                    Err(e)
                }
            };
            let _ = switched.send(result);
        }
    }
}

pub fn spawn(trigger: Trigger) -> Started {
    let (presses_tx, presses) = flume::unbounded();
    let (ready_tx, ready_rx) = flume::bounded(1);
    let (switched_tx, switched) = flume::unbounded();
    let spawned = std::thread::Builder::new()
        .name("hotkey".into())
        .spawn(move || run(trigger, presses_tx, ready_tx, switched_tx));
    let ready = match spawned {
        Ok(_) => ready_rx
            .recv()
            .map_err(|_| "the hotkey thread exited before registering".to_string()),
        Err(e) => Err(format!("could not start the hotkey thread: {e}")),
    };
    match ready {
        Ok((thread, error)) => Started {
            hotkey: Some(Hotkey { thread, switched }),
            presses,
            error,
        },
        Err(e) => Started {
            hotkey: None,
            presses,
            error: Some(e),
        },
    }
}

impl Hotkey {
    pub fn switch_to(&self, trigger: Trigger) -> Result<(), String> {
        // SAFETY: posts a plain message, carrying no pointers, to the hotkey thread's queue.
        unsafe { PostThreadMessageW(self.thread, SWITCH, WPARAM(trigger.index()), LPARAM(0)) }
            .map_err(|e| e.message())?;
        self.switched
            .recv_timeout(SWITCH_TIMEOUT)
            .map_err(|_| "the hotkey thread did not answer".to_string())?
    }
}
