use gpui::{App, KeyBinding, actions};

pub const KEY_CONTEXT: &str = "StartLauncher";
pub const ENV_CONTEXT: &str = "StartEnv";

actions!(
    start_launcher,
    [
        SelectPrev,
        SelectNext,
        SelectFirst,
        SelectLast,
        RunSelected,
        Hide,
        EnvSave,
        EnvClose
    ]
);

pub fn bind(cx: &mut App) {
    let at = Some(KEY_CONTEXT);
    let env = Some(ENV_CONTEXT);
    cx.bind_keys([
        KeyBinding::new("up", SelectPrev, at),
        KeyBinding::new("down", SelectNext, at),
        KeyBinding::new("pageup", SelectFirst, at),
        KeyBinding::new("pagedown", SelectLast, at),
        KeyBinding::new("enter", RunSelected, at),
        KeyBinding::new("escape", Hide, at),
        KeyBinding::new("enter", EnvSave, env),
        KeyBinding::new("escape", EnvClose, env),
    ]);
}
