#![windows_subsystem = "windows"]

mod cli;
mod git;
mod harness;
mod keymap_file;
mod lsp;
mod lsp_state;
#[cfg(target_os = "macos")]
mod native_window;
mod open_windows;
mod recent;
mod recent_json;
mod state_file;
mod tabs_state;
mod theme;
mod tree_state;
mod ui;
mod worktree;
mod wrap_prefs;

#[cfg(test)]
mod cli_tests;
#[cfg(test)]
mod e2e;
#[cfg(test)]
mod keymap_file_tests;
#[cfg(test)]
mod snapshot_entry;

use std::ffi::OsString;

use gpui::{App, AppContext, Bounds, Entity, QuitMode, Window, px, size};

use open_windows::Listening;
use theme::layout;

fn setup(cx: &mut App) {
    theme::install(cx);
    ui::keys::register(cx);
    ui::keys::bind_all(cx, &keymap_file::KeymapFile::default());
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

fn flag(name: &str) -> bool {
    std::env::args_os().skip(1).any(|a| a == name)
}

fn listen() -> Option<Listening> {
    open_windows::listen(&recent::state_dir()?)
        .inspect_err(|e| eprintln!("a second start cannot reach this window: {e}"))
        .ok()
}

fn main() {
    let args: Vec<OsString> = std::env::args_os().skip(1).collect();
    if args.first().is_some_and(|a| a == "--roles") {
        cli::attach_console();
        for (name, (_, token)) in ui::settings::sample::emitted() {
            println!("{name}\t{token}");
        }
        std::process::exit(0);
    }
    if let Some(code) = cli::run(&args) {
        std::process::exit(code);
    }
    let has_settings = args
        .iter()
        .any(|arg| arg.to_string_lossy().starts_with("--settings"));
    let wants = ui::launch::Launch::from_args(args)
        .wants()
        .filter(|_| !has_settings);
    let mut turn = None;
    if let Some((dir, wants)) = recent::state_dir().zip(wants.as_ref()) {
        turn = open_windows::wait_for_turn(&dir, &wants.root)
            .inspect_err(|e| eprintln!("another start for this folder may be under way: {e}"))
            .ok();
        if open_windows::shown_elsewhere(&dir, wants) {
            return;
        }
    }
    ui_kit_gpui::login_env::adopt();
    let listening = listen();
    let started_with = wants.map(|wants| wants.root);
    let app = gpui_platform::application().with_quit_mode(QuitMode::LastWindowClosed);
    app.run(move |cx: &mut App| {
        setup(cx);
        ui::keymap_live::follow(cx);
        ui_kit_gpui::appearance_store::follow_saved(cx);
        if let Some(dir) = recent::state_dir() {
            ui_kit_gpui::syntax_store::follow(dir.join("syntax-colors.yaml"), cx);
        }
        let bounds = Bounds::centered(
            None,
            size(px(layout::WINDOW_WIDTH), px(layout::WINDOW_HEIGHT)),
            cx,
        );
        cx.open_window(
            ui_kit_gpui::chrome::window_options(
                "Git",
                bounds,
                size(px(layout::WINDOW_MIN_WIDTH), px(layout::WINDOW_MIN_HEIGHT)),
            ),
            |window, cx| {
                let shell = root(std::env::args_os().skip(1), window, cx);
                if let Some(listening) = listening {
                    shell.update(cx, |shell, cx| {
                        shell.follow_second_starts(listening, started_with, window, cx);
                    });
                }
                shell
            },
        )
        .unwrap();
        drop(turn);
        cx.activate(true);
        use ui::settings::Page;
        let page = [
            ("--settings", Page::Appearance),
            ("--settings=syntax", Page::Syntax),
            ("--settings=keys", Page::Keys),
        ]
        .into_iter()
        .find(|(name, _)| flag(name));
        if let Some((_, page)) = page {
            ui::settings::open_on(Some(page), cx);
        }
    });
}
