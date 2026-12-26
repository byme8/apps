use gpui::Action;

use crate::menu::MenuItem;
use crate::text_field::{Copy, Cut, Delete, Paste, Redo, SelectAll, Undo};

pub struct Applicable {
    pub undo: bool,
    pub redo: bool,
    pub selection: bool,
    pub copy: bool,
    pub paste: bool,
    pub select_all: bool,
}

fn item(label: &'static str, keys: &'static str, enabled: bool, action: impl Action) -> MenuItem {
    MenuItem::action(label, enabled, move |window, cx| {
        window.dispatch_action(action.boxed_clone(), cx)
    })
    .shortcut(keys)
}

pub fn items(can: Applicable) -> Vec<MenuItem> {
    let mac = cfg!(target_os = "macos");
    let pick = |win: &'static str, macos: &'static str| if mac { macos } else { win };
    vec![
        item("Undo", pick("Ctrl+Z", "Cmd+Z"), can.undo, Undo),
        item("Redo", pick("Ctrl+Y", "Cmd+Shift+Z"), can.redo, Redo),
        MenuItem::separator(),
        item("Cut", pick("Ctrl+X", "Cmd+X"), can.copy, Cut),
        item("Copy", pick("Ctrl+C", "Cmd+C"), can.copy, Copy),
        item("Paste", pick("Ctrl+V", "Cmd+V"), can.paste, Paste),
        item("Delete", pick("Del", "Delete"), can.selection, Delete),
        MenuItem::separator(),
        item(
            "Select all",
            pick("Ctrl+A", "Cmd+A"),
            can.select_all,
            SelectAll,
        ),
    ]
}
