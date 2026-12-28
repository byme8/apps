use tauri::ipc::Channel;
use tauri::{State, WebviewWindow};

use super::{Desk, name_of};
use crate::desk::Note;
use crate::link::change::Batch;
use crate::link::intent::Intent;

#[tauri::command]
pub fn subscribe(changes: Channel<Batch>, window: WebviewWindow, desk: State<Desk>) {
    let Some(window) = name_of(&window) else {
        return;
    };
    let send = Box::new(move |batch| changes.send(batch).is_ok());
    let _ = desk.send(Note::Subscribe { window, send });
}

#[tauri::command]
pub fn intend(intent: Intent, window: WebviewWindow, desk: State<Desk>) {
    if let Some(window) = name_of(&window) {
        let _ = desk.send(Note::Intent { window, intent });
    }
}

#[tauri::command]
pub fn drag(window: WebviewWindow) {
    let _ = window.start_dragging();
}

#[tauri::command]
pub fn zoom(window: WebviewWindow) {
    let is_zoomed = window.is_maximized().unwrap_or_default();
    let _ = if is_zoomed {
        window.unmaximize()
    } else {
        window.maximize()
    };
}
