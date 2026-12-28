use objc2::{MainThreadMarker, sel};
use objc2_app_kit::{NSApplication, NSPasteboard, NSPasteboardTypeString};
use objc2_foundation::NSString;

pub fn copy(text: &str) {
    let board = NSPasteboard::generalPasteboard();
    board.clearContents();
    // SAFETY: the name of the type is a constant of AppKit that lives as long as the process.
    let plain = unsafe { NSPasteboardTypeString };
    board.setString_forType(&NSString::from_str(text), plain);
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
