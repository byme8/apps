use std::ffi::CStr;
use std::mem;
use std::ptr;
use std::sync::OnceLock;
use std::sync::atomic::{AtomicBool, Ordering};

use flume::Sender;
use objc2::ffi::class_addMethod;
use objc2::runtime::{AnyClass, AnyObject, Imp, Sel};
use objc2::{ClassType, MainThreadMarker, msg_send, sel};
use objc2_app_kit::NSApplication;

use crate::desk::{Note, QuitBy};

const DELEGATE: &CStr = c"TaoAppDelegateParent";
const TERMINATE_NOW: usize = 1;
const TERMINATE_LATER: usize = 2;
const RETURNS_UNSIGNED_TAKES_OBJECT: &CStr = c"Q@:@";
const RETURNS_NOTHING_TAKES_OBJECT: &CStr = c"v@:@";

static DESK: OnceLock<Sender<Note>> = OnceLock::new();
static IS_WAITING: AtomicBool = AtomicBool::new(false);
static IS_ENDING: AtomicBool = AtomicBool::new(false);
static IS_ASKED_AGAIN: AtomicBool = AtomicBool::new(false);

type ShouldTerminate = extern "C-unwind" fn(&AnyObject, Sel, &AnyObject) -> usize;
type Terminate = extern "C-unwind" fn(&AnyObject, Sel, *mut AnyObject);

fn ask_desk() -> bool {
    let quit = Note::Quit { by: QuitBy::System };
    DESK.get().is_some_and(|desk| desk.send(quit).is_ok())
}

extern "C-unwind" fn should_terminate(_: &AnyObject, _: Sel, _: &AnyObject) -> usize {
    let is_asked = ask_desk();
    IS_WAITING.store(is_asked, Ordering::Relaxed);
    if is_asked {
        TERMINATE_LATER
    } else {
        TERMINATE_NOW
    }
}

extern "C-unwind" fn terminate(app: &AnyObject, _: Sel, sender: *mut AnyObject) {
    if IS_WAITING.load(Ordering::Relaxed) && ask_desk() {
        return;
    }
    if IS_ENDING.swap(true, Ordering::Relaxed) {
        IS_ASKED_AGAIN.store(true, Ordering::Relaxed);
        return;
    }
    loop {
        // SAFETY: `app` is the NSApplication whose subclass this method was added to, and
        // `sender` is passed on as it came.
        let _: () = unsafe { msg_send![super(app, NSApplication::class()), terminate: sender] };
        if !IS_ASKED_AGAIN.swap(false, Ordering::Relaxed) {
            break;
        }
    }
    IS_ENDING.store(false, Ordering::Relaxed);
}

fn add(class: &AnyClass, selector: Sel, method: Imp, types: &CStr) -> bool {
    // SAFETY: the class is registered and never disposed of, and both callers give the types of
    // their method: the result, the receiver, the selector and one object.
    unsafe {
        class_addMethod(
            ptr::from_ref(class).cast_mut(),
            selector,
            method,
            types.as_ptr(),
        )
    }
    .as_bool()
}

pub fn install() -> Result<(), &'static str> {
    let main = MainThreadMarker::new().ok_or("this is not the main thread")?;
    let class = AnyClass::get(DELEGATE).ok_or("tao's application delegate was not found")?;
    let selector = sel!(applicationShouldTerminate:);
    if class.responds_to(selector) {
        return Err("tao answers applicationShouldTerminate: itself");
    }
    // SAFETY: an `Imp` is a function pointer of any signature, called with the one given to `add`.
    let (asked, begun) = unsafe {
        (
            mem::transmute::<ShouldTerminate, Imp>(should_terminate),
            mem::transmute::<Terminate, Imp>(terminate),
        )
    };
    if !add(class, selector, asked, RETURNS_UNSIGNED_TAKES_OBJECT) {
        return Err("the method could not be added to tao's application delegate");
    }
    let app = NSApplication::sharedApplication(main);
    let class = AnyObject::class(&app);
    if class == NSApplication::class() {
        return Err("tao no longer has an application class of its own");
    }
    if !add(class, sel!(terminate:), begun, RETURNS_NOTHING_TAKES_OBJECT) {
        return Err("tao answers terminate: itself");
    }
    Ok(())
}

pub fn ask(desk: Sender<Note>) {
    let _ = DESK.set(desk);
}

pub fn answer(may_quit: bool) -> bool {
    let Some(main) = MainThreadMarker::new() else {
        return false;
    };
    let was_waiting = IS_WAITING.swap(false, Ordering::Relaxed);
    if was_waiting {
        NSApplication::sharedApplication(main).replyToApplicationShouldTerminate(may_quit);
    }
    was_waiting
}
