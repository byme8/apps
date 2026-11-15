use windows::Win32::UI::Input::KeyboardAndMouse::{
    MOD_ALT, MOD_NOREPEAT, RegisterHotKey, VK_SPACE,
};
use windows::Win32::UI::WindowsAndMessaging::{GetMessageW, MSG, WM_HOTKEY};

const HOTKEY_ID: i32 = 1;

pub fn spawn() -> Result<flume::Receiver<()>, String> {
    let (tx, rx) = flume::unbounded();
    let (ready_tx, ready_rx) = flume::bounded::<Result<(), String>>(1);
    std::thread::Builder::new()
        .name("hotkey".into())
        .spawn(move || {
            // SAFETY: a null HWND binds the hotkey to this thread's message queue, which the
            // loop below drains for the life of the thread.
            let registered = unsafe {
                RegisterHotKey(None, HOTKEY_ID, MOD_ALT | MOD_NOREPEAT, VK_SPACE.0 as u32)
            };
            if let Err(e) = registered {
                let _ = ready_tx.send(Err(format!(
                    "Alt+Space could not be registered as a hotkey (another app may hold it): {e}"
                )));
                return;
            }
            let _ = ready_tx.send(Ok(()));
            let mut msg = MSG::default();
            // SAFETY: `msg` is a valid, writable MSG for the duration of each call.
            while unsafe { GetMessageW(&mut msg, None, 0, 0) }.0 > 0 {
                if msg.message == WM_HOTKEY
                    && msg.wParam.0 == HOTKEY_ID as usize
                    && tx.send(()).is_err()
                {
                    break;
                }
            }
        })
        .map_err(|e| format!("could not start the hotkey thread: {e}"))?;
    ready_rx
        .recv()
        .map_err(|_| "the hotkey thread exited before registering".to_string())??;
    Ok(rx)
}
