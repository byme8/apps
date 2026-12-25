mod panel;
mod processes;

use gpui::{App, KeyBinding, actions};

pub use panel::TerminalPanel;

actions!(harness, [ToggleTerminal]);

const KEYS: &str = "ctrl-`";
const TOGGLE_TIP: &str = "Terminal (Ctrl+`)";

pub fn bind_keys(cx: &mut App) {
    cx.bind_keys([KeyBinding::new(KEYS, ToggleTerminal, None)]);
}
