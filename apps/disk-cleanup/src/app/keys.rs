use gpui::{App, KeyBinding, actions};

actions!(
    disk_cleanup,
    [
        Up,
        Down,
        Home,
        End,
        PageUp,
        PageDown,
        First,
        Last,
        Right,
        Left,
        Backspace,
        Space,
        Enter,
        Delete,
        DeletePermanent,
        CycleSort,
        Escape,
        ToggleDevtools,
    ]
);

pub const KEY_CONTEXT: &str = "DiskCleanup";

pub fn bind_keys(cx: &mut App) {
    ui_kit_gpui::focus::bind_keys(cx);
    let ctx = Some(KEY_CONTEXT);
    // BUG: `secondary-` panics in `KeyBinding::new` at the pinned gpui rev, so the modifier is
    // chosen explicitly (cmd on macOS, ctrl elsewhere).
    let mac = cfg!(target_os = "macos");
    let first = if mac { "cmd-pageup" } else { "ctrl-pageup" };
    let last = if mac { "cmd-pagedown" } else { "ctrl-pagedown" };
    let sort = if mac { "cmd-s" } else { "ctrl-s" };
    cx.bind_keys([
        KeyBinding::new("up", Up, ctx),
        KeyBinding::new("down", Down, ctx),
        KeyBinding::new("home", Home, ctx),
        KeyBinding::new("end", End, ctx),
        KeyBinding::new("pageup", PageUp, ctx),
        KeyBinding::new("pagedown", PageDown, ctx),
        KeyBinding::new(first, First, ctx),
        KeyBinding::new(last, Last, ctx),
        KeyBinding::new("right", Right, ctx),
        KeyBinding::new("left", Left, ctx),
        KeyBinding::new("backspace", Backspace, ctx),
        KeyBinding::new("space", Space, ctx),
        KeyBinding::new("enter", Enter, ctx),
        KeyBinding::new("delete", Delete, ctx),
        KeyBinding::new("shift-delete", DeletePermanent, ctx),
        KeyBinding::new(sort, CycleSort, ctx),
        KeyBinding::new("escape", Escape, ctx),
        KeyBinding::new("f12", ToggleDevtools, ctx),
    ]);
}
