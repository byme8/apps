#![windows_subsystem = "windows"]

mod git;
mod recent;
mod recent_json;
mod state_file;
mod syntax;
mod theme;
mod tree_state;
mod ui;

#[cfg(test)]
mod e2e;

use gpui::{App, AppContext, Bounds, QuitMode, px, size};

use theme::layout;

fn main() {
    let app = gpui_platform::application().with_quit_mode(QuitMode::LastWindowClosed);
    app.run(move |cx: &mut App| {
        theme::install(cx);
        ui_kit_gpui::appearance_store::follow_saved(cx);
        ui_kit_gpui::bind_keys(cx);
        ui::keys::bind(cx);
        let mut launch = ui::launch::Launch::from_args(std::env::args_os().skip(1));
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
            |window, cx| {
                cx.new(|cx| {
                    let mut shell = ui::shell::Shell::new(launch.path.take(), window, cx);
                    shell.launch = launch;
                    shell
                })
            },
        )
        .unwrap();
        cx.activate(true);
    });
}
