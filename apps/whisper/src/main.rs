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
    #[cfg(target_os = "macos")]
    let requests = match platform::mac::instance::claim() {
        platform::mac::instance::Claim::First(requests) => requests,
        platform::mac::instance::Claim::Second => return,
    };
    #[cfg(not(target_os = "macos"))]
    let requests = flume::unbounded().1;
    let (reopened, reopens) = flume::unbounded();
    gpui_platform::application().run(move |cx: &mut App| {
        #[cfg(target_os = "macos")]
        {
            platform::mac::hide_dock_icon();
            platform::mac::instance::forward_reopen(reopened);
        }
        theme::install(cx, suite::THEME);
        appearance_store::follow_saved(cx);
        ui_kit_gpui::bind_keys(cx);
        app::start(settings::AppSettings::load(), [requests, reopens], cx);
    });
}
