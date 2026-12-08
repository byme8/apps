use gpui::{App, KeyBinding, actions};

use super::keys::KEY_CONTEXT;

actions!(
    nobs_git_lsp,
    [GoToDefinition, FindUsages, FindImplementations, GoBack]
);

pub fn bind(cx: &mut App) {
    let at = Some(KEY_CONTEXT);
    cx.bind_keys([
        KeyBinding::new("f12", GoToDefinition, at),
        KeyBinding::new("shift-f12", FindUsages, at),
        KeyBinding::new("ctrl-f12", FindImplementations, at),
        KeyBinding::new("alt-left", GoBack, at),
    ]);
    if cfg!(target_os = "macos") {
        cx.bind_keys([KeyBinding::new("ctrl--", GoBack, at)]);
    }
}

pub fn back_label() -> &'static str {
    if cfg!(target_os = "macos") {
        "Ctrl+- or Alt+Left"
    } else {
        "Alt+Left"
    }
}
