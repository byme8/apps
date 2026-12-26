#![windows_subsystem = "windows"]

mod app;
mod audio;
mod devices;
mod edit;
mod encode;
mod fixture;
mod flac;
mod flow;
mod keys;
mod mix;
mod playback;
mod playback_voice;
mod project;
mod recorder;
mod theme;
mod ui_axis;
mod ui_bar;
mod ui_dialogs;
mod ui_filter_cards;
mod ui_filter_details;
mod ui_filter_fields;
mod ui_filter_param;
mod ui_filters;
mod ui_flow_dialogs;
mod ui_flow_row;
mod ui_gesture;
mod ui_lane;
mod ui_lane_flow;
mod ui_lane_look;
mod ui_mic;
mod ui_mod_fields;
mod ui_mods;
mod ui_nav;
mod ui_record;
mod ui_side;
mod ui_tools;
mod ui_wave;
mod ui_wave_paint;
mod view;

#[cfg(test)]
mod e2e;
#[cfg(test)]
mod snapshot_entry;
#[cfg(test)]
mod test_folder;

use std::ffi::OsString;

use gpui::{App, AppContext, Bounds, Entity, Window, px, size};

const WIDTH: f32 = 1300.0;
const HEIGHT: f32 = 800.0;
const MIN_WIDTH: f32 = 900.0;
const MIN_HEIGHT: f32 = 500.0;

fn setup(cx: &mut App) {
    theme::install(cx);
    ui_kit_gpui::bind_keys(cx);
    keys::bind(cx);
}

fn root(
    args: impl IntoIterator<Item = OsString>,
    window: &mut Window,
    cx: &mut App,
) -> Entity<app::App> {
    let open = args.into_iter().next().map(std::path::PathBuf::from);
    cx.new(|cx| app::App::new(open, window, cx))
}

fn main() {
    ui_kit_gpui::login_env::adopt();
    let app = gpui_platform::application().with_quit_mode(gpui::QuitMode::LastWindowClosed);
    app.run(move |cx: &mut App| {
        setup(cx);
        ui_kit_gpui::appearance_store::follow_saved(cx);
        let bounds = Bounds::centered(None, size(px(WIDTH), px(HEIGHT)), cx);
        cx.open_window(
            ui_kit_gpui::chrome::window_options(
                "Record",
                bounds,
                size(px(MIN_WIDTH), px(MIN_HEIGHT)),
            ),
            |window, cx| root(std::env::args_os().skip(1), window, cx),
        )
        .unwrap();
        cx.activate(true);
    });
}
