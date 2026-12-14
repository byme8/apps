#![windows_subsystem = "windows"]

mod git;
mod harness;
mod lsp;
mod lsp_state;
mod recent;
mod recent_json;
mod sidebar_state;
mod state_file;
mod syntax;
mod tabs_state;
mod theme;
mod tree_state;
mod ui;
mod wrap_prefs;

#[cfg(test)]
mod e2e;
#[cfg(test)]
mod snapshot_entry;

use std::ffi::OsString;

use gpui::{App, AppContext, Bounds, Entity, QuitMode, Window, px, size};

use theme::layout;

fn setup(cx: &mut App) {
    theme::install(cx);
    ui_kit_gpui::bind_keys(cx);
    ui::keys::bind(cx);
    ui_kit_terminal::bind_keys(cx);
}

fn root(
    args: impl IntoIterator<Item = OsString>,
    window: &mut Window,
    cx: &mut App,
) -> Entity<ui::shell::Shell> {
    let mut launch = ui::launch::Launch::from_args(args);
    cx.new(|cx| {
        let mut shell = ui::shell::Shell::new(launch.path.take(), window, cx);
        shell.launch = launch;
        shell
    })
}

fn main() {
    ui_kit_gpui::login_env::adopt();
    let app = gpui_platform::application().with_quit_mode(QuitMode::LastWindowClosed);
    app.run(move |cx: &mut App| {
        setup(cx);
        ui_kit_gpui::appearance_store::follow_saved(cx);
        let bounds = Bounds::centered(
            None,
            size(px(layout::WINDOW_WIDTH), px(layout::WINDOW_HEIGHT)),
            cx,
        );
        cx.open_window(
            ui_kit_gpui::chrome::window_options(
                "NoBS Git",
                bounds,
                size(px(layout::WINDOW_MIN_WIDTH), px(layout::WINDOW_MIN_HEIGHT)),
            ),
            |window, cx| root(std::env::args_os().skip(1), window, cx),
        )
        .unwrap();
        cx.activate(true);
    });
}
