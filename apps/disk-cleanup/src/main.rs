#![windows_subsystem = "windows"]

mod app;
mod autoscroll;
mod chrome;
mod columns;
mod dialogs;
mod fixture;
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
#[cfg(test)]
mod snapshot_entry;

use std::ffi::OsString;
use std::path::PathBuf;
use std::sync::Arc;

use gpui::{App, AppContext, Bounds, Entity, QuitMode, Window, px, size};

use app::DiskView;
use state::AppState;
use theme::layout;
use ui_kit_gpui::frame;

#[derive(Default)]
struct Launch {
    path: Option<PathBuf>,
    select: Option<PathBuf>,
    quick_fixes: bool,
}

impl Launch {
    fn from_args(args: impl IntoIterator<Item = OsString>) -> Self {
        let mut launch = Self::default();
        let mut args = args.into_iter();
        while let Some(arg) = args.next() {
            match arg.to_str() {
                Some("--quick-fixes") => launch.quick_fixes = true,
                Some("--select") => launch.select = args.next().map(PathBuf::from),
                _ => launch.path = Some(PathBuf::from(arg)),
            }
        }
        launch
    }
}

fn setup(cx: &mut App) {
    theme::install(cx);
    app::bind_keys(cx);
}

fn disk_view(launch: Launch, window: &mut Window, cx: &mut App) -> Entity<DiskView> {
    let follow = frame::follow(window, cx);
    cx.new(|cx| {
        let drives = if fixture::enabled() {
            Vec::new()
        } else {
            ops::list_drives()
        };
        let mut state = AppState::new(Arc::new(ops::SystemOps), drives);
        state.reveal_after_scan = launch.select;
        if let Some(path) = launch.path {
            state.start_scan(path, None);
        }
        let mut view = DiskView::new(state, window, cx);
        view.chrome.frame = Some(follow);
        view
    })
}

fn quick_fixes_view(window: &mut Window, cx: &mut App) -> Entity<quick_fixes::QuickFixes> {
    let follow = frame::follow(window, cx);
    cx.new(|cx| quick_fixes::QuickFixes::new(window, follow, cx))
}

fn open_main(launch: Launch, cx: &mut App) {
    let bounds = Bounds::centered(
        None,
        size(px(layout::WINDOW_WIDTH), px(layout::WINDOW_HEIGHT)),
        cx,
    );
    cx.open_window(
        ui_kit_gpui::chrome::window_options(
            "Disk Cleanup",
            bounds,
            size(px(layout::WINDOW_MIN_WIDTH), px(layout::WINDOW_MIN_HEIGHT)),
        ),
        |window, cx| disk_view(launch, window, cx),
    )
    .unwrap();
}

fn main() {
    ui_kit_gpui::login_env::adopt();
    let launch = Launch::from_args(std::env::args_os().skip(1));
    let app = gpui_platform::application().with_quit_mode(QuitMode::LastWindowClosed);
    app.run(move |cx: &mut App| {
        setup(cx);
        ui_kit_gpui::appearance_store::follow_saved(cx);
        if launch.quick_fixes {
            cx.open_window(quick_fixes::options(None, cx), quick_fixes_view)
                .unwrap();
        } else {
            open_main(launch, cx);
        }
    });
}
