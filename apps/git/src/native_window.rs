use gpui::Window;
use objc2::msg_send;
use objc2::rc::Retained;
use objc2::runtime::AnyObject;
use raw_window_handle::{HasWindowHandle, RawWindowHandle};

pub fn restore(window: &Window) {
    let Ok(handle) = HasWindowHandle::window_handle(window) else {
        return;
    };
    let RawWindowHandle::AppKit(handle) = handle.as_raw() else {
        return;
    };
    // SAFETY: the handle borrows `window`, so its NSView is alive here, and gpui windows live on
    // the main thread, where NSView and the NSWindow it returns may be used.
    unsafe {
        let view: &AnyObject = handle.ns_view.cast().as_ref();
        let native: Option<Retained<AnyObject>> = msg_send![view, window];
        let Some(native) = native else {
            return;
        };
        let is_minimized: bool = msg_send![&*native, isMiniaturized];
        if is_minimized {
            let _: () = msg_send![&*native, deminiaturize: None::<&AnyObject>];
        }
    }
}
