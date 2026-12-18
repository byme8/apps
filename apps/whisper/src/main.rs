#![windows_subsystem = "windows"]
#![allow(dead_code, unused)]

mod app;
mod audio;
#[cfg(test)]
mod e2e;
mod fixture;
mod hygiene;
mod input;
mod language;
mod model;
mod platform;
mod session;
mod settings;
#[cfg(test)]
mod snapshot_entry;
mod transcription;
mod tuning;
mod ui;

use std::ffi::OsString;

use gpui::{App, Entity, QuitMode, Window};
use ui_kit_gpui::{appearance_store, suite, theme};

#[cfg(test)]
fn setup(cx: &mut App) {
    theme::install(cx, suite::THEME);
    appearance_store::follow_saved(cx);
    ui_kit_gpui::bind_keys(cx);
}

#[cfg(test)]
fn root(
    args: impl IntoIterator<Item = OsString>,
    window: &mut Window,
    cx: &mut App,
) -> Entity<fixture::Stage> {
    fixture::stage(args, window, cx)
}

fn main() {
    ui_kit_gpui::login_env::adopt();
    #[cfg(target_os = "macos")]
    let requests = match platform::mac::instance::claim() {
        platform::mac::instance::Claim::First(requests) => requests,
        platform::mac::instance::Claim::Second => return,
    };
    #[cfg(target_os = "windows")]
    let requests = match platform::win::instance::claim() {
        platform::win::instance::Claim::First(requests) => requests,
        platform::win::instance::Claim::Second => return,
    };
    #[cfg(not(any(target_os = "macos", target_os = "windows")))]
    let requests = flume::unbounded().1;
    let (reopened, reopens) = flume::unbounded();
    let app = gpui_platform::application().with_quit_mode(QuitMode::Explicit);
    app.run(move |cx: &mut App| {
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
