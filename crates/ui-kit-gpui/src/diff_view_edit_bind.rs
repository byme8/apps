use gpui::{App, KeyBinding, actions};

pub const EDIT_CONTEXT: &str = "KitDiffEdit";

actions!(
    ui_kit_diff_edit,
    [
        Left,
        Right,
        Up,
        Down,
        SelectLeft,
        SelectRight,
        SelectUp,
        SelectDown,
        WordLeft,
        WordRight,
        SelectWordLeft,
        SelectWordRight,
        Home,
        End,
        SelectHome,
        SelectEnd,
        LineStart,
        SelectLineStart,
        DeleteToLineStart,
        DocStart,
        DocEnd,
        SelectDocStart,
        SelectDocEnd,
        PageUp,
        PageDown,
        SelectPageUp,
        SelectPageDown,
        Backspace,
        Delete,
        WordBackspace,
        WordDelete,
        Newline,
        Indent,
        Undo,
        Redo,
        Cut,
        Paste
    ]
);

pub fn bind_edit_keys(cx: &mut App) {
    let mac = cfg!(target_os = "macos");
    let m = |win: &'static str, mac_key: &'static str| if mac { mac_key } else { win };
    let ctx = Some(EDIT_CONTEXT);
    cx.bind_keys([
        KeyBinding::new("left", Left, ctx),
        KeyBinding::new("right", Right, ctx),
        KeyBinding::new("up", Up, ctx),
        KeyBinding::new("down", Down, ctx),
        KeyBinding::new("shift-left", SelectLeft, ctx),
        KeyBinding::new("shift-right", SelectRight, ctx),
        KeyBinding::new("shift-up", SelectUp, ctx),
        KeyBinding::new("shift-down", SelectDown, ctx),
        KeyBinding::new(m("ctrl-left", "alt-left"), WordLeft, ctx),
        KeyBinding::new(m("ctrl-right", "alt-right"), WordRight, ctx),
        KeyBinding::new(m("ctrl-shift-left", "alt-shift-left"), SelectWordLeft, ctx),
        KeyBinding::new(
            m("ctrl-shift-right", "alt-shift-right"),
            SelectWordRight,
            ctx,
        ),
        KeyBinding::new(m("home", "cmd-left"), Home, ctx),
        KeyBinding::new(m("end", "cmd-right"), End, ctx),
        KeyBinding::new(m("shift-home", "cmd-shift-left"), SelectHome, ctx),
        KeyBinding::new(m("shift-end", "cmd-shift-right"), SelectEnd, ctx),
        KeyBinding::new(m("ctrl-home", "cmd-up"), DocStart, ctx),
        KeyBinding::new(m("ctrl-end", "cmd-down"), DocEnd, ctx),
        KeyBinding::new(m("ctrl-shift-home", "cmd-shift-up"), SelectDocStart, ctx),
        KeyBinding::new(m("ctrl-shift-end", "cmd-shift-down"), SelectDocEnd, ctx),
        KeyBinding::new("pageup", PageUp, ctx),
        KeyBinding::new("pagedown", PageDown, ctx),
        KeyBinding::new("shift-pageup", SelectPageUp, ctx),
        KeyBinding::new("shift-pagedown", SelectPageDown, ctx),
        KeyBinding::new("backspace", Backspace, ctx),
        KeyBinding::new("shift-backspace", Backspace, ctx),
        KeyBinding::new("delete", Delete, ctx),
        KeyBinding::new(m("ctrl-backspace", "alt-backspace"), WordBackspace, ctx),
        KeyBinding::new(m("ctrl-delete", "alt-delete"), WordDelete, ctx),
        KeyBinding::new("enter", Newline, ctx),
        KeyBinding::new("tab", Indent, ctx),
        KeyBinding::new(m("ctrl-z", "cmd-z"), Undo, ctx),
        KeyBinding::new(m("ctrl-y", "cmd-shift-z"), Redo, ctx),
        KeyBinding::new(m("ctrl-shift-z", "cmd-y"), Redo, ctx),
        KeyBinding::new(m("ctrl-x", "cmd-x"), Cut, ctx),
        KeyBinding::new(m("ctrl-v", "cmd-v"), Paste, ctx),
    ]);
    if mac {
        cx.bind_keys([
            KeyBinding::new("home", Home, ctx),
            KeyBinding::new("end", End, ctx),
            KeyBinding::new("shift-home", SelectHome, ctx),
            KeyBinding::new("shift-end", SelectEnd, ctx),
            KeyBinding::new("ctrl-a", LineStart, ctx),
            KeyBinding::new("ctrl-e", End, ctx),
            KeyBinding::new("ctrl-shift-a", SelectLineStart, ctx),
            KeyBinding::new("ctrl-shift-e", SelectEnd, ctx),
            KeyBinding::new("ctrl-b", Left, ctx),
            KeyBinding::new("ctrl-f", Right, ctx),
            KeyBinding::new("ctrl-p", Up, ctx),
            KeyBinding::new("ctrl-n", Down, ctx),
            KeyBinding::new("cmd-backspace", DeleteToLineStart, ctx),
        ]);
    }
}
