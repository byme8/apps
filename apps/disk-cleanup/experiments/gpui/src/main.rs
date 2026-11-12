#![windows_subsystem = "windows"]

#[allow(dead_code)]
#[path = "../../../src/ops.rs"]
mod ops;
#[allow(dead_code)]
#[path = "../../../src/scanner.rs"]
mod scanner;
#[allow(dead_code)]
#[path = "../../../src/tree.rs"]
mod tree;

#[allow(dead_code)]
mod app;
#[allow(dead_code)]
mod chrome;
#[allow(dead_code)]
mod columns;
#[allow(dead_code)]
mod devtools;
#[allow(dead_code)]
mod dialogs;
#[allow(dead_code)]
mod inspector;
#[allow(dead_code)]
mod kit;
#[allow(dead_code)]
mod screens;
#[allow(dead_code)]
mod state;
#[allow(dead_code)]
mod theme;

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

fn main() {
    let initial = std::env::args_os().nth(1).map(PathBuf::from);
    gpui_platform::application().run(move |cx: &mut App| {
        theme::install(cx);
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
                cx.new(|cx| {
                    let mut state = AppState::new(Arc::new(ops::SystemOps), ops::list_drives());
                    if let Some(path) = initial {
                        state.start_scan(path, None);
                    }
                    DiskView::new(state, window, cx)
                })
            },
        )
        .unwrap();
        cx.activate(true);
    });
}
