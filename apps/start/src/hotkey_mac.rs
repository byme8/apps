use std::cell::Cell;
use std::ffi::c_void;
use std::sync::OnceLock;

use crate::trigger::Trigger;

const K_EVENT_CLASS_KEYBOARD: u32 = u32::from_be_bytes(*b"keyb");
const K_EVENT_HOT_KEY_PRESSED: u32 = 6;
const K_VK_SPACE: u32 = 49;
const OPTION_KEY: u32 = 0x0800;
const CONTROL_KEY: u32 = 0x1000;
const HOTKEY_SIGNATURE: u32 = u32::from_be_bytes(*b"NOBS");
const HOTKEY_ID: u32 = 1;

#[repr(C)]
struct EventTypeSpec {
    event_class: u32,
    event_kind: u32,
}

#[repr(C)]
struct EventHotKeyID {
    signature: u32,
    id: u32,
}

type EventTargetRef = *mut c_void;
type EventHandlerCallRef = *mut c_void;
type EventRef = *mut c_void;
type EventHandlerRef = *mut c_void;
type EventHotKeyRef = *mut c_void;
type OSStatus = i32;

type EventHandlerUPP = unsafe extern "C" fn(
    next_handler: EventHandlerCallRef,
    event: EventRef,
    user_data: *mut c_void,
) -> OSStatus;

#[link(name = "Carbon", kind = "framework")]
unsafe extern "C" {
    fn GetApplicationEventTarget() -> EventTargetRef;
    fn InstallEventHandler(
        target: EventTargetRef,
        handler: EventHandlerUPP,
        num_types: u32,
        list: *const EventTypeSpec,
        user_data: *mut c_void,
        out_ref: *mut EventHandlerRef,
    ) -> OSStatus;
    fn RegisterEventHotKey(
        hot_key_code: u32,
        hot_key_modifiers: u32,
        hot_key_id: EventHotKeyID,
        target: EventTargetRef,
        options: u32,
        out_ref: *mut EventHotKeyRef,
    ) -> OSStatus;
    fn UnregisterEventHotKey(hot_key: EventHotKeyRef) -> OSStatus;
}

static PRESSES: OnceLock<flume::Sender<()>> = OnceLock::new();
static HANDLER_INSTALLED: OnceLock<bool> = OnceLock::new();

unsafe extern "C" fn on_hotkey(
    _next: EventHandlerCallRef,
    _event: EventRef,
    _data: *mut c_void,
) -> OSStatus {
    if let Some(tx) = PRESSES.get() {
        let _ = tx.send(());
    }
    0
}

pub struct Hotkey {
    handle: Cell<*mut c_void>,
}

pub struct Started {
    pub hotkey: Option<Hotkey>,
    pub presses: flume::Receiver<()>,
    pub error: Option<String>,
}

fn ensure_handler(presses: &flume::Sender<()>) -> Result<(), String> {
    let _ = PRESSES.set(presses.clone());
    let mut installed = true;
    HANDLER_INSTALLED.get_or_init(|| {
        let spec = EventTypeSpec {
            event_class: K_EVENT_CLASS_KEYBOARD,
            event_kind: K_EVENT_HOT_KEY_PRESSED,
        };
        let mut out: EventHandlerRef = std::ptr::null_mut();
        // SAFETY: target is the process application event target and spec lives across the call.
        let status = unsafe {
            InstallEventHandler(
                GetApplicationEventTarget(),
                on_hotkey,
                1,
                &spec,
                std::ptr::null_mut(),
                &mut out,
            )
        };
        installed = status == 0;
        installed
    });
    if *HANDLER_INSTALLED.get().unwrap_or(&false) {
        Ok(())
    } else {
        Err("could not install the Carbon hotkey handler".into())
    }
}

fn register(trigger: Trigger) -> Result<EventHotKeyRef, String> {
    let modifiers = match trigger {
        Trigger::AltSpace => OPTION_KEY,
        Trigger::CtrlSpace => CONTROL_KEY,
        Trigger::WinKey => {
            return Err(
                "Command key alone is not supported on macOS; use Option+Space or Ctrl+Space."
                    .into(),
            );
        }
    };
    let id = EventHotKeyID {
        signature: HOTKEY_SIGNATURE,
        id: HOTKEY_ID,
    };
    let mut out: EventHotKeyRef = std::ptr::null_mut();
    // SAFETY: target is the process application event target and out is a valid out-pointer.
    let status = unsafe {
        RegisterEventHotKey(
            K_VK_SPACE,
            modifiers,
            id,
            GetApplicationEventTarget(),
            0,
            &mut out,
        )
    };
    if status == 0 && !out.is_null() {
        Ok(out)
    } else {
        Err(format!(
            "{} could not be registered as a hotkey (OSStatus {status}).",
            trigger.label()
        ))
    }
}

fn unregister(handle: EventHotKeyRef) {
    if !handle.is_null() {
        // SAFETY: handle came from RegisterEventHotKey and is unregistered once.
        unsafe {
            UnregisterEventHotKey(handle);
        }
    }
}

pub fn spawn(trigger: Trigger) -> Started {
    let (tx, presses) = flume::unbounded();
    if let Err(e) = ensure_handler(&tx) {
        return Started {
            hotkey: None,
            presses,
            error: Some(e),
        };
    }
    match register(trigger) {
        Ok(handle) => Started {
            hotkey: Some(Hotkey {
                handle: Cell::new(handle),
            }),
            presses,
            error: None,
        },
        Err(e) => Started {
            hotkey: Some(Hotkey {
                handle: Cell::new(std::ptr::null_mut()),
            }),
            presses,
            error: Some(e),
        },
    }
}

impl Hotkey {
    pub fn switch_to(&self, trigger: Trigger) -> Result<(), String> {
        let old = self.handle.replace(std::ptr::null_mut());
        unregister(old);
        match register(trigger) {
            Ok(next) => {
                self.handle.set(next);
                Ok(())
            }
            Err(e) => Err(e),
        }
    }
}

impl Drop for Hotkey {
    fn drop(&mut self) {
        unregister(self.handle.replace(std::ptr::null_mut()));
    }
}
