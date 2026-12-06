// TODO: remove these __START_* hooks once the launcher can be shown and captured through the hotkey path.
use gpui::{Context, Window};
use ui_kit_gpui::appearance_store;

use crate::command_dialog_kind::CommandKind;
use crate::launcher::Launcher;

const SHOW_ON_BOOT: &str = "__START_SHOW_ON_BOOT";
const QUERY: &str = "__START_QUERY";
const DIALOG: &str = "__START_DIALOG";
const SETTINGS: &str = "__START_SETTINGS";

pub fn isolated() -> bool {
    appearance_store::capture_override().is_some() || crate::fixture::active()
}

pub fn query() -> Option<String> {
    std::env::var(QUERY).ok()
}

pub fn keep_dialog() -> bool {
    std::env::var_os(DIALOG).is_some() && env_window().is_none() && !webcam_window()
}

pub fn webcam_window() -> bool {
    std::env::var(DIALOG).is_ok_and(|kind| kind == "webcam")
}

pub fn env_window() -> Option<bool> {
    match std::env::var(DIALOG).as_deref() {
        Ok("env") => Some(false),
        Ok("path") => Some(true),
        _ => None,
    }
}

pub fn open_settings() -> bool {
    std::env::var_os(SETTINGS).is_some()
}

pub fn apply(launcher: &mut Launcher, window: &mut Window, cx: &mut Context<Launcher>) {
    if std::env::var_os(SHOW_ON_BOOT).is_some() {
        cx.defer_in(window, |_, window, _| crate::window_ctl::show(window));
    }
    if keep_dialog() {
        launcher.open_dialog(None, window, cx);
        if std::env::var(DIALOG).is_ok_and(|kind| kind == "status") {
            crate::command_dialog::set_kind(launcher, CommandKind::Status, cx);
        }
    }
}
