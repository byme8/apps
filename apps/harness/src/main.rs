#![windows_subsystem = "windows"]

mod args;
mod console;
#[cfg(test)]
mod e2e;
mod files;
mod guard;
mod harness;
mod instance;
#[cfg(target_os = "macos")]
mod macos;
mod process;
mod repository;
#[cfg(test)]
mod seed;
mod server;
#[cfg(test)]
mod snapshot_entry;
mod state_file;
mod store;
mod thread;
mod ui;

use gpui::{App, AppContext, Bounds, Entity, QuitMode, Window, WindowHandle, WindowId, px, size};
use ui_kit_gpui::{appearance_store, chrome, suite, theme};

use args::Args;
use instance::Start;
use ui::shell::{Quit, Shell};

const WINDOW_WIDTH: f32 = 1280.0;
const WINDOW_HEIGHT: f32 = 800.0;
const WINDOW_MIN_WIDTH: f32 = 480.0;
const WINDOW_MIN_HEIGHT: f32 = 360.0;

fn setup(cx: &mut App) {
    theme::install(cx, suite::THEME);
    ui_kit_gpui::bind_keys(cx);
    ui::settings::bind_keys(cx);
    ui::cite::bind_keys(cx);
    ui::shell::bind_keys(cx);
    console::window::bind_keys(cx);
    ui_kit_terminal::bind_keys(cx);
    appearance_store::follow_saved(cx);
}

fn root(args: Args, window: &mut Window, cx: &mut App) -> Entity<Shell> {
    cx.new(|cx| Shell::new(args, window, cx))
}

fn quit_with(main: WindowId, cx: &mut App) {
    cx.on_window_closed(move |cx, closed| {
        if closed == main {
            for other in cx.windows() {
                let _ = other.update(cx, |_, window, _| window.remove_window());
            }
            cx.quit();
        }
    })
    .detach();
}

fn ask_to_quit(main: WindowHandle<Shell>, cx: &mut App) {
    let may_quit = main.update(cx, |shell, window, cx| {
        let may_quit = shell.ask_to_quit(window, cx);
        if !may_quit {
            window.activate_window();
        }
        may_quit
    });
    if may_quit.unwrap_or(true) {
        cx.quit();
    }
}

fn open_windows(args: Args, cx: &mut App) {
    let wanted = size(px(WINDOW_WIDTH), px(WINDOW_HEIGHT));
    let has_console = args.has_console;
    let (beside, bounds) = if has_console {
        console::window::side_by_side(wanted, px(WINDOW_MIN_WIDTH), cx)
    } else {
        let alone = Bounds::centered(None, wanted, cx);
        (alone, alone)
    };
    let mut options = chrome::window_options(
        "Harness",
        bounds,
        size(px(WINDOW_MIN_WIDTH), px(WINDOW_MIN_HEIGHT)),
    );
    if let Some(titlebar) = &mut options.titlebar {
        titlebar.traffic_light_position = chrome::tall_lights();
    }
    let main = cx
        .open_window(options, |window, cx| root(args, window, cx))
        .unwrap();
    quit_with(main.window_id(), cx);
    cx.on_action(move |_: &Quit, cx| cx.defer(move |cx| ask_to_quit(main, cx)));
    if has_console && let Ok(shell) = main.update(cx, |_, _, cx| cx.entity()) {
        console::window::open(shell, beside, cx);
        let _ = main.update(cx, |_, window, _| window.activate_window());
    }
}

fn main() {
    guard::run_if_asked();
    ui_kit_gpui::login_env::adopt();
    let mut args = match Args::parse(std::env::args_os().skip(1)) {
        Ok(args) => args,
        Err(problem) => {
            eprintln!("{problem}");
            std::process::exit(2);
        }
    };
    args.hold = Some(match instance::start(&args.data, &args.wants()) {
        Start::First(held) => Ok(held),
        Start::Alone(note) => Err(note),
        Start::Asked => return,
    });
    #[cfg(target_os = "macos")]
    macos::quit_check::install();
    let app = gpui_platform::application().with_quit_mode(QuitMode::Explicit);
    app.run(move |cx: &mut App| {
        setup(cx);
        open_windows(args, cx);
        cx.activate(true);
    });
}
