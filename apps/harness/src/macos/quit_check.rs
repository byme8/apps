use std::ffi::CStr;
use std::mem;
use std::ptr;

use objc2::ffi::class_addMethod;
use objc2::runtime::{AnyClass, AnyObject, Imp, Sel};
use objc2::sel;

use super::quit_requests;

const DELEGATE: &CStr = c"GPUIApplicationDelegate";
const TERMINATE_NOW: usize = 1;
const TERMINATE_LATER: usize = 2;
const RETURNS_UNSIGNED_TAKES_OBJECT: &CStr = c"Q@:@";

type ShouldTerminate = extern "C-unwind" fn(&AnyObject, Sel, &AnyObject) -> usize;

extern "C-unwind" fn should_terminate(_: &AnyObject, _: Sel, app: &AnyObject) -> usize {
    if quit_requests::must_wait(app) {
        TERMINATE_LATER
    } else {
        TERMINATE_NOW
    }
}

fn add() -> Result<(), &'static str> {
    let class = AnyClass::get(DELEGATE).ok_or("gpui's application delegate was not found")?;
    let selector = sel!(applicationShouldTerminate:);
    if class.responds_to(selector) {
        return Err("gpui answers applicationShouldTerminate: itself");
    }
    let method: ShouldTerminate = should_terminate;
    // SAFETY: the class is registered and never disposed of, no instance exists before the app
    // runs, and the type string describes `ShouldTerminate`: an unsigned 64-bit result, the
    // receiver, the selector and one object.
    let is_added = unsafe {
        class_addMethod(
            ptr::from_ref(class).cast_mut(),
            selector,
            mem::transmute::<ShouldTerminate, Imp>(method),
            RETURNS_UNSIGNED_TAKES_OBJECT.as_ptr(),
        )
    };
    if is_added.as_bool() {
        Ok(())
    } else {
        Err("the method could not be added to gpui's application delegate")
    }
}

pub fn install() {
    if let Err(problem) = add() {
        eprintln!("Harness does not ask before a quit from the Dock or a logout: {problem}");
    }
}
