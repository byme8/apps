#![windows_subsystem = "windows"]

mod admin;
mod cells;
mod column_resize;
mod column_widths;
#[cfg(test)]
mod e2e;
mod effects;
mod elevation;
mod end_actions;
mod end_dialog;
mod end_many;
mod end_task;
mod filter_field;
mod format;
mod group_actions;
mod group_dialog;
mod group_dialog_view;
mod groups;
mod keys;
mod list_sync;
mod locate;
mod model;
mod perf;
mod row_menu;
mod sample;
mod section_label;
mod settings;
mod shell;
mod speed;
mod status_bar;
mod table_keys;
mod table_view;
mod theme;
mod tree;
mod type_ahead;
mod views;

use gpui::{App, AppContext, Bounds, QuitMode, px, size};

use theme::layout;

fn main() {
    let elevated = elevation::is_elevated();
    if elevated {
        sample::net::start();
    }
    let app = gpui_platform::application().with_quit_mode(QuitMode::LastWindowClosed);
    app.run(move |cx: &mut App| {
        cx.on_app_quit(|_| {
            sample::net::stop();
            async {}
        })
        .detach();
        theme::install(cx);
        ui_kit_gpui::appearance_store::follow_saved(cx);
        ui_kit_gpui::bind_keys(cx);
        keys::bind(cx);
        let bounds = Bounds::centered(
            None,
            size(px(layout::WINDOW_WIDTH), px(layout::WINDOW_HEIGHT)),
            cx,
        );
        cx.open_window(
            ui_kit_gpui::chrome::window_options(
                "Task Manager",
                bounds,
                size(px(layout::WINDOW_MIN_WIDTH), px(layout::WINDOW_MIN_HEIGHT)),
            ),
            |window, cx| {
                cx.new(|cx| shell::Shell::new(effects::Boot::system(elevated), window, cx))
            },
        )
        .unwrap();
        cx.activate(true);
    });
}
