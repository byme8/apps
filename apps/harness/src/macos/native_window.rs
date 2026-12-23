use gpui::Window;
use objc2::msg_send;
use objc2::rc::Retained;
use objc2::runtime::AnyObject;
use raw_window_handle::{HasWindowHandle, RawWindowHandle};

pub struct NativeWindow(Retained<AnyObject>);

impl NativeWindow {
    pub fn of(window: &Window) -> Option<Self> {
        let handle = HasWindowHandle::window_handle(window).ok()?;
        let RawWindowHandle::AppKit(handle) = handle.as_raw() else {
            return None;
        };
        // SAFETY: the handle borrows `window`, so its NSView is alive here, and gpui windows
        // live on the main thread, where NSView may be asked for its window.
        let native: Option<Retained<AnyObject>> = unsafe {
            let view: &AnyObject = handle.ns_view.cast().as_ref();
            msg_send![view, window]
        };
        native.map(Self)
    }

    pub fn restore(&self) {
        // SAFETY: this is a retained NSWindow, and gpui's foreground tasks, the only callers,
        // run on the main thread.
        unsafe {
            let is_minimized: bool = msg_send![&*self.0, isMiniaturized];
            if is_minimized {
                let _: () = msg_send![&*self.0, deminiaturize: None::<&AnyObject>];
            }
        }
    }
}
