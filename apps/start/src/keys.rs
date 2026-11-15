use gpui::{App, KeyBinding, actions};

pub const KEY_CONTEXT: &str = "StartLauncher";

actions!(
    start_launcher,
    [
        SelectPrev,
        SelectNext,
        SelectFirst,
        SelectLast,
        RunSelected,
        Hide
    ]
);

pub fn bind(cx: &mut App) {
    let at = Some(KEY_CONTEXT);
    cx.bind_keys([
        KeyBinding::new("up", SelectPrev, at),
        KeyBinding::new("down", SelectNext, at),
        KeyBinding::new("pageup", SelectFirst, at),
        KeyBinding::new("pagedown", SelectLast, at),
        KeyBinding::new("enter", RunSelected, at),
        KeyBinding::new("escape", Hide, at),
    ]);
}
