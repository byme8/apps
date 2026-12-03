use gpui::Window;
use objc2::runtime::{AnyObject, Bool};
use objc2::{Encode, Encoding, class, msg_send};
use raw_window_handle::{HasWindowHandle, RawWindowHandle};

use crate::theme::layout;

#[repr(C)]
#[derive(Clone, Copy)]
struct NSPoint {
    x: f64,
    y: f64,
}

#[repr(C)]
#[derive(Clone, Copy)]
struct NSSize {
    width: f64,
    height: f64,
}

#[repr(C)]
#[derive(Clone, Copy)]
struct NSRect {
    origin: NSPoint,
    size: NSSize,
}

unsafe impl Encode for NSPoint {
    const ENCODING: Encoding = Encoding::Struct("CGPoint", &[f64::ENCODING, f64::ENCODING]);
}

unsafe impl Encode for NSSize {
    const ENCODING: Encoding = Encoding::Struct("CGSize", &[f64::ENCODING, f64::ENCODING]);
}

unsafe impl Encode for NSRect {
    const ENCODING: Encoding = Encoding::Struct("CGRect", &[NSPoint::ENCODING, NSSize::ENCODING]);
}

const NS_FLOATING_WINDOW_LEVEL: isize = 3;
const NS_ACTIVATION_POLICY_ACCESSORY: isize = 1;

pub fn keep_out_of_dock() {
    // SAFETY: called on the main thread inside gpui's run, after NSApplication is created.
    unsafe {
        let app: *mut AnyObject = msg_send![class!(NSApplication), sharedApplication];
        let _: Bool = msg_send![app, setActivationPolicy: NS_ACTIVATION_POLICY_ACCESSORY];
    }
}

fn ns_window(window: &Window) -> Option<*mut AnyObject> {
    let handle = HasWindowHandle::window_handle(window).ok()?;
    let RawWindowHandle::AppKit(h) = handle.as_raw() else {
        return None;
    };
    let view: *mut AnyObject = h.ns_view.as_ptr().cast();
    // SAFETY: `view` is the live NSView belonging to `window`.
    let win: *mut AnyObject = unsafe { msg_send![view, window] };
    (!win.is_null()).then_some(win)
}

pub fn is_shown(window: &Window) -> bool {
    let Some(win) = ns_window(window) else {
        return false;
    };
    // SAFETY: `win` is a live NSWindow owned by gpui on the main thread.
    unsafe {
        let visible: Bool = msg_send![win, isVisible];
        let key: Bool = msg_send![win, isKeyWindow];
        visible.as_bool() && key.as_bool()
    }
}

pub fn show(window: &Window) {
    let Some(win) = ns_window(window) else {
        return;
    };
    // SAFETY: `win` is a live NSWindow owned by gpui on the main thread.
    unsafe {
        let screen = cursor_screen();
        if !screen.is_null() {
            let work: NSRect = msg_send![screen, visibleFrame];
            let w = f64::from(layout::WINDOW_WIDTH);
            let h = f64::from(layout::WINDOW_HEIGHT);
            let frame = NSRect {
                origin: NSPoint {
                    x: work.origin.x + (work.size.width - w) / 2.0,
                    y: work.origin.y + (work.size.height - h) / 2.0,
                },
                size: NSSize {
                    width: w,
                    height: h,
                },
            };
            let _: () = msg_send![win, setFrame: frame, display: Bool::YES];
        }
        let _: () = msg_send![win, setLevel: NS_FLOATING_WINDOW_LEVEL];
        let _: () = msg_send![win, setHidesOnDeactivate: Bool::NO];
        let _: () = msg_send![win, makeKeyAndOrderFront: std::ptr::null::<AnyObject>()];
        let app: *mut AnyObject = msg_send![class!(NSApplication), sharedApplication];
        let _: () = msg_send![app, activateIgnoringOtherApps: Bool::YES];
    }
}

unsafe fn other_window_visible(app: *mut AnyObject, launcher: *mut AnyObject) -> bool {
    let windows: *mut AnyObject = unsafe { msg_send![app, windows] };
    if windows.is_null() {
        return false;
    }
    let count: usize = unsafe { msg_send![windows, count] };
    (0..count).any(|i| {
        let w: *mut AnyObject = unsafe { msg_send![windows, objectAtIndex: i] };
        let visible: Bool = unsafe { msg_send![w, isVisible] };
        w != launcher && visible.as_bool()
    })
}

pub fn hide(window: &Window) {
    let Some(win) = ns_window(window) else {
        return;
    };
    // SAFETY: `win` is a live NSWindow owned by gpui on the main thread.
    unsafe {
        let _: () = msg_send![win, orderOut: std::ptr::null::<AnyObject>()];
    }
}

pub fn dismiss(window: &Window) {
    let Some(win) = ns_window(window) else {
        return;
    };
    // SAFETY: `win` is a live NSWindow owned by gpui and `app` the shared NSApplication, both on the main thread.
    unsafe {
        let was_visible: Bool = msg_send![win, isVisible];
        let _: () = msg_send![win, orderOut: std::ptr::null::<AnyObject>()];
        let app: *mut AnyObject = msg_send![class!(NSApplication), sharedApplication];
        if was_visible.as_bool() && !other_window_visible(app, win) {
            let _: () = msg_send![app, hide: std::ptr::null::<AnyObject>()];
        }
    }
}

unsafe fn cursor_screen() -> *mut AnyObject {
    let cursor: NSPoint = unsafe { msg_send![class!(NSEvent), mouseLocation] };
    let screens: *mut AnyObject = unsafe { msg_send![class!(NSScreen), screens] };
    if !screens.is_null() {
        let count: usize = unsafe { msg_send![screens, count] };
        for i in 0..count {
            let screen: *mut AnyObject = unsafe { msg_send![screens, objectAtIndex: i] };
            let frame: NSRect = unsafe { msg_send![screen, frame] };
            if cursor.x >= frame.origin.x
                && cursor.x <= frame.origin.x + frame.size.width
                && cursor.y >= frame.origin.y
                && cursor.y <= frame.origin.y + frame.size.height
            {
                return screen;
            }
        }
    }
    unsafe { msg_send![class!(NSScreen), mainScreen] }
}
