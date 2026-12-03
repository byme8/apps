#![windows_subsystem = "windows"]
#![allow(dead_code, unused)]

mod app;
mod audio;
mod hygiene;
mod input;
mod language;
mod model;
mod platform;
mod session;
mod settings;
mod transcription;
mod tuning;
mod ui;

use gpui::App;
use ui_kit_gpui::{appearance_store, suite, theme};

fn main() {
    gpui_platform::application().run(move |cx: &mut App| {
        #[cfg(target_os = "macos")]
        platform::mac::hide_dock_icon();
        theme::install(cx, suite::THEME);
        appearance_store::follow_saved(cx);
        ui_kit_gpui::bind_keys(cx);
        app::start(settings::AppSettings::load(), cx);
    });
}
