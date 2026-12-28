use objc2_core_foundation::{CFString, CFUserNotification};

const STOP: usize = 0;
const NEVER: f64 = 0.0;

pub fn show(title: &str, text: &str) {
    let (title, text) = (CFString::from_str(title), CFString::from_str(text));
    let mut answer = 0;
    // SAFETY: the strings live until the call returns, and `answer` is a live place for one value.
    unsafe {
        CFUserNotification::display_alert(
            NEVER,
            STOP,
            None,
            None,
            None,
            Some(&title),
            Some(&text),
            None,
            None,
            None,
            &mut answer,
        );
    }
}
