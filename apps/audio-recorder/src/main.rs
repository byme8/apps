#![windows_subsystem = "windows"]

mod app;
mod audio;
mod devices;
mod edit;
mod encode;
mod flac;
mod keys;
mod mix;
mod playback;
mod project;
mod recorder;
mod theme;
mod ui_bar;
mod ui_dialogs;
mod ui_gesture;
mod ui_mods;
mod ui_nav;
mod ui_record;
mod ui_side;
mod ui_tools;
mod ui_wave;
mod view;

use gpui::{AppContext, Bounds, px, size};

const WIDTH: f32 = 1300.0;
const HEIGHT: f32 = 800.0;
const MIN_WIDTH: f32 = 900.0;
const MIN_HEIGHT: f32 = 500.0;

fn main() {
    let open = std::env::args_os().nth(1).map(std::path::PathBuf::from);
    let app = gpui_platform::application().with_quit_mode(gpui::QuitMode::LastWindowClosed);
    app.run(move |cx: &mut gpui::App| {
        theme::install(cx);
        ui_kit_gpui::appearance_store::follow_saved(cx);
        ui_kit_gpui::bind_keys(cx);
        keys::bind(cx);
        let bounds = Bounds::centered(None, size(px(WIDTH), px(HEIGHT)), cx);
        cx.open_window(
            ui_kit_gpui::chrome::window_options("Audio Recorder", bounds, size(px(MIN_WIDTH), px(MIN_HEIGHT))),
            |window, cx| cx.new(|cx| app::App::new(open, window, cx)),
        )
        .unwrap();
        cx.activate(true);
    });
}
