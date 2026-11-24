#![windows_subsystem = "windows"]

mod app;
mod autoscroll;
mod chrome;
mod columns;
mod devtools;
mod dialogs;
mod inspector;
mod ops;
mod quick_fixes;
mod scanner;
mod screens;
mod state;
mod theme;
mod tree;

#[cfg(test)]
mod e2e;

use std::path::PathBuf;
use std::sync::Arc;

use gpui::{
    App, AppContext, Bounds, TitlebarOptions, WindowBounds, WindowDecorations, WindowOptions, px,
    size,
};

use app::DiskView;
use state::AppState;
use theme::layout;
use ui_kit_gpui::frame;

fn main() {
    let initial = std::env::args_os().nth(1).map(PathBuf::from);
    gpui_platform::application().run(move |cx: &mut App| {
        theme::install(cx);
        ui_kit_gpui::appearance_store::follow_saved(cx);
        app::bind_keys(cx);
        let bounds = Bounds::centered(
            None,
            size(px(layout::WINDOW_WIDTH), px(layout::WINDOW_HEIGHT)),
            cx,
        );
        cx.open_window(
            WindowOptions {
                window_bounds: Some(WindowBounds::Windowed(bounds)),
                titlebar: Some(TitlebarOptions {
                    title: Some("Disk Cleanup".into()),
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
                let follow = frame::follow(window, cx);
                cx.new(|cx| {
                    let mut state = AppState::new(Arc::new(ops::SystemOps), ops::list_drives());
                    if let Some(path) = initial {
                        state.start_scan(path, None);
                    }
                    let mut view = DiskView::new(state, window, cx);
                    view.chrome.frame = Some(follow);
                    view
                })
            },
        )
        .unwrap();
        cx.activate(true);
    });
}
