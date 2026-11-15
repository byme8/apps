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

use gpui::{
    App, AppContext, Bounds, TitlebarOptions, WindowBounds, WindowDecorations, WindowOptions, px,
    size,
};

use theme::layout;

fn main() {
    let elevated = elevation::is_elevated();
    if elevated {
        sample::net::start();
    }
    gpui_platform::application().run(move |cx: &mut App| {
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
            WindowOptions {
                window_bounds: Some(WindowBounds::Windowed(bounds)),
                titlebar: Some(TitlebarOptions {
                    title: Some("Task Manager".into()),
                    appears_transparent: true,
                    traffic_light_position: None,
                }),
                window_decorations: Some(WindowDecorations::Client),
                app_owns_titlebar_drag: true,
                window_min_size: Some(size(
                    px(layout::WINDOW_MIN_WIDTH),
                    px(layout::WINDOW_MIN_HEIGHT),
                )),
                ..Default::default()
            },
            |window, cx| {
                cx.new(|cx| shell::Shell::new(effects::Boot::system(elevated), window, cx))
            },
        )
        .unwrap();
        cx.activate(true);
    });
}
