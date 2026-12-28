use tauri::ipc::{Channel, InvokeResponseBody};
use tauri::{State, WebviewWindow};

use super::{Desk, name_of};
use crate::desk::{Note, Watch};
use crate::thread::ThreadId;

#[tauri::command]
pub fn watch_terminal(
    thread: u64,
    cols: u16,
    rows: u16,
    bytes: Channel<InvokeResponseBody>,
    window: WebviewWindow,
    desk: State<Desk>,
) {
    let Some(window) = name_of(&window) else {
        return;
    };
    let watch = Watch {
        thread: ThreadId(thread),
        cols,
        rows,
    };
    let send = Box::new(move |piece| bytes.send(InvokeResponseBody::Raw(piece)).is_ok());
    let _ = desk.send(Note::WatchTerminal {
        window,
        watch,
        send,
    });
}
