use objc2::{MainThreadMarker, sel};
use objc2_app_kit::{NSApplication, NSPasteboard, NSPasteboardTypeString};
use objc2_foundation::NSString;

const CONCEALED: &str = "org.nspasteboard.ConcealedType";

fn put(board: &NSPasteboard, text: &str, is_secret: bool) {
    board.clearContents();
    if is_secret {
        board.setString_forType(&NSString::new(), &NSString::from_str(CONCEALED));
    }
    // SAFETY: the name of the type is a constant of AppKit that lives as long as the process.
    let plain = unsafe { NSPasteboardTypeString };
    board.setString_forType(&NSString::from_str(text), plain);
}

pub fn copy(text: &str) {
    put(&NSPasteboard::generalPasteboard(), text, false);
}

pub fn copy_secret(text: &str) {
    put(&NSPasteboard::generalPasteboard(), text, true);
}

pub fn paste() {
    let Some(main) = MainThreadMarker::new() else {
        return;
    };
    let app = NSApplication::sharedApplication(main);
    // SAFETY: `paste:` takes one object that may be nil, and without a target the first
    // responder that knows it is asked.
    unsafe { app.sendAction_to_from(sel!(paste:), None, None) };
}
