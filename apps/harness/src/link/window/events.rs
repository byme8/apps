use tauri::menu::MenuEvent;
use tauri::{AppHandle, Manager, RunEvent, WindowEvent};

use super::{Desk, LONGEST_LEAVE, drops, menu};
use crate::desk::{self, Note, QuitBy, WindowName};
use crate::link::intent::Intent;

fn tell(app: &AppHandle, note: Note) {
    if let Some(desk) = app.try_state::<Desk>() {
        let _ = desk.send(note);
    }
}

pub fn chosen(app: &AppHandle, event: MenuEvent) {
    if event.id() == menu::QUIT {
        tell(app, Note::Quit { by: QuitBy::User });
    } else if event.id() == menu::SETTINGS {
        let (window, intent) = (WindowName::Main, Intent::OpenSettings);
        tell(app, Note::Intent { window, intent });
    } else if event.id() == menu::CLOSE {
        close_further(app);
    }
}

fn close_further(app: &AppHandle) {
    let further = WindowName::ALL.into_iter();
    let mut further = further.filter(|name| *name != WindowName::Main);
    let is_focused = |name: &WindowName| {
        let window = app.get_webview_window(name.label());
        window.is_some_and(|window| window.is_focused().unwrap_or(false))
    };
    if let Some(window) = further.find(is_focused) {
        let intent = Intent::CloseWindow;
        tell(app, Note::Intent { window, intent });
    }
}

pub fn heard(app: &AppHandle, event: RunEvent) {
    match event {
        RunEvent::Exit => {
            if let Some(desk) = app.try_state::<Desk>() {
                desk::leave(&desk, LONGEST_LEAVE);
            }
        }
        RunEvent::WindowEvent { label, event, .. } => {
            if let Some(window) = WindowName::of_label(&label) {
                of_window(app, window, event);
            }
        }
        _ => {}
    }
}

fn of_window(app: &AppHandle, window: WindowName, event: WindowEvent) {
    match event {
        WindowEvent::CloseRequested { api, .. } if window == WindowName::Main => {
            api.prevent_close();
            tell(app, Note::Quit { by: QuitBy::User });
        }
        WindowEvent::Focused(is_active) => {
            tell(app, Note::Active { window, is_active });
        }
        WindowEvent::Destroyed if window != WindowName::Main => {
            tell(app, Note::Closed { window });
        }
        WindowEvent::DragDrop(event) => drops::dragged(app, window, &event),
        _ => {}
    }
}
