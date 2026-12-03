use std::cell::OnceCell;
use std::ffi::c_void;
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::ptr::NonNull;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc;
use std::thread::{self, JoinHandle};
use std::time::Instant;

use objc2_core_foundation::{
    CFMachPort, CFRetained, CFRunLoop, kCFRunLoopCommonModes, kCFRunLoopDefaultMode,
};
use objc2_core_graphics::{
    CGEvent, CGEventField, CGEventMask, CGEventSource, CGEventSourceStateID, CGEventTapLocation,
    CGEventTapOptions, CGEventTapPlacement, CGEventTapProxy, CGEventType,
};

use crate::input::{Key, KeyEvent, Modifiers};
use crate::platform::{KeyObserver, KeySink, PlatformError};

mod flags;
use flags::modifiers_from;

const OBSERVED: [CGEventType; 6] = [
    CGEventType::FlagsChanged,
    CGEventType::KeyDown,
    CGEventType::KeyUp,
    CGEventType::LeftMouseDown,
    CGEventType::RightMouseDown,
    CGEventType::OtherMouseDown,
];

const LOOP_SLICE_SECONDS: f64 = 1.0;

struct TapContext {
    sink: KeySink,
    port: OnceCell<CFRetained<CFMachPort>>,
}

impl TapContext {
    fn handle(&self, kind: CGEventType, event: &CGEvent) {
        let at = Instant::now();
        let modifiers = || modifiers_from(CGEvent::flags(Some(event)));
        let key = || {
            Key(
                CGEvent::integer_value_field(Some(event), CGEventField::KeyboardEventKeycode)
                    as u16,
            )
        };
        match kind {
            CGEventType::TapDisabledByTimeout | CGEventType::TapDisabledByUserInput => {
                if let Some(port) = self.port.get() {
                    CGEvent::tap_enable(port, true);
                }
            }
            CGEventType::FlagsChanged => (self.sink)(KeyEvent::ModifiersChanged {
                modifiers: modifiers(),
                at,
            }),
            CGEventType::KeyDown => (self.sink)(KeyEvent::KeyDown {
                key: key(),
                modifiers: modifiers(),
                at,
            }),
            CGEventType::KeyUp => (self.sink)(KeyEvent::KeyUp {
                key: key(),
                modifiers: modifiers(),
                at,
            }),
            CGEventType::LeftMouseDown
            | CGEventType::RightMouseDown
            | CGEventType::OtherMouseDown => (self.sink)(KeyEvent::PointerDown { at }),
            _ => {}
        }
    }
}

unsafe extern "C-unwind" fn on_event(
    _proxy: CGEventTapProxy,
    kind: CGEventType,
    event: NonNull<CGEvent>,
    info: *mut c_void,
) -> *mut CGEvent {
    // SAFETY: `info` is the `TapContext` leaked by `run_tap`; it is freed only after the tap is
    // invalidated and the run loop that delivers this callback has returned, on this same thread.
    let context = unsafe { &*(info as *const TapContext) };
    // SAFETY: the tap guarantees `event` is a valid CGEvent for the duration of the callback.
    let event_ref = unsafe { event.as_ref() };
    let _ = catch_unwind(AssertUnwindSafe(|| context.handle(kind, event_ref)));
    event.as_ptr()
}

struct LoopHandle(CFRetained<CFRunLoop>);

// SAFETY: the handle is only used for `CFRunLoopStop`, which Core Foundation documents as callable
// from any thread to stop another thread's run loop.
unsafe impl Send for LoopHandle {}

fn run_tap(
    sink: KeySink,
    stop: Arc<AtomicBool>,
    ready: mpsc::Sender<Result<LoopHandle, PlatformError>>,
) {
    let context = Box::into_raw(Box::new(TapContext {
        sink,
        port: OnceCell::new(),
    }));
    let mask: CGEventMask = OBSERVED.iter().fold(0, |mask, kind| mask | (1 << kind.0));
    // SAFETY: `on_event` has the CGEventTapCallBack signature and `context` stays alive until after
    // the tap is invalidated below. ListenOnly makes the tap unable to drop or alter events.
    let port = unsafe {
        CGEvent::tap_create(
            CGEventTapLocation::SessionEventTap,
            CGEventTapPlacement::HeadInsertEventTap,
            CGEventTapOptions::ListenOnly,
            mask,
            Some(on_event),
            context.cast(),
        )
    };
    let (Some(port), Some(run_loop)) = (port, CFRunLoop::current()) else {
        // SAFETY: no tap delivers callbacks with `context`, so this is its only owner.
        drop(unsafe { Box::from_raw(context) });
        let _ = ready.send(Err(PlatformError(
            "the keyboard tap could not be created (Input Monitoring not granted?)".into(),
        )));
        return;
    };
    // SAFETY: `context` is live and callbacks only run on this thread once the run loop runs below.
    let _ = unsafe { &*context }.port.set(port.clone());
    let source = CFMachPort::new_run_loop_source(None, Some(&port), 0);
    // SAFETY: reading immutable Core Foundation constants.
    let (common, default) = unsafe { (kCFRunLoopCommonModes, kCFRunLoopDefaultMode) };
    run_loop.add_source(source.as_deref(), common);
    CGEvent::tap_enable(&port, true);
    let _ = ready.send(Ok(LoopHandle(run_loop.clone())));

    while !stop.load(Ordering::Acquire) {
        CFRunLoop::run_in_mode(default, LOOP_SLICE_SECONDS, false);
    }

    CGEvent::tap_enable(&port, false);
    run_loop.remove_source(source.as_deref(), common);
    port.invalidate();
    // SAFETY: the tap is invalidated and the loop no longer runs, so no callback can use `context`.
    drop(unsafe { Box::from_raw(context) });
}

struct Worker {
    stop: Arc<AtomicBool>,
    run_loop: LoopHandle,
    thread: JoinHandle<()>,
}

pub struct MacKeyObserver {
    worker: Option<Worker>,
}

impl MacKeyObserver {
    pub fn new() -> Self {
        MacKeyObserver { worker: None }
    }
}

impl Default for MacKeyObserver {
    fn default() -> Self {
        Self::new()
    }
}

impl Drop for MacKeyObserver {
    fn drop(&mut self) {
        self.stop();
    }
}

impl KeyObserver for MacKeyObserver {
    fn start(&mut self, sink: KeySink) -> Result<(), PlatformError> {
        self.stop();
        let stop = Arc::new(AtomicBool::new(false));
        let (ready_tx, ready_rx) = mpsc::channel();
        let thread_stop = stop.clone();
        let thread = thread::Builder::new()
            .name("key-tap".into())
            .spawn(move || run_tap(sink, thread_stop, ready_tx))
            .map_err(|error| PlatformError(format!("key tap thread: {error}")))?;
        match ready_rx.recv() {
            Ok(Ok(run_loop)) => {
                self.worker = Some(Worker {
                    stop,
                    run_loop,
                    thread,
                });
                Ok(())
            }
            Ok(Err(error)) => {
                let _ = thread.join();
                Err(error)
            }
            Err(_) => {
                let _ = thread.join();
                Err(PlatformError(
                    "the key tap thread exited before starting".into(),
                ))
            }
        }
    }

    fn stop(&mut self) {
        let Some(worker) = self.worker.take() else {
            return;
        };
        worker.stop.store(true, Ordering::Release);
        worker.run_loop.0.stop();
        let _ = worker.thread.join();
    }

    fn is_running(&self) -> bool {
        self.worker
            .as_ref()
            .is_some_and(|worker| !worker.thread.is_finished())
    }

    fn current_modifiers(&self) -> Modifiers {
        modifiers_from(CGEventSource::flags_state(
            CGEventSourceStateID::HIDSystemState,
        ))
    }
}
