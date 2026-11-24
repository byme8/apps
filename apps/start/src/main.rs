#![windows_subsystem = "windows"]

mod apps;
mod autostart;
mod brand;
mod command_dialog;
mod command_dialog_kind;
mod command_dialog_view;
mod commands;
mod env_editor;
mod env_list;
mod env_path;
mod env_vars;
mod env_window;
mod hotkey;
mod icon_pixels;
mod icons;
mod instance;
mod item;
mod keys;
mod launch;
mod launcher;
mod launcher_boot;
mod launcher_list;
mod launcher_menu;
mod launcher_results;
mod launcher_status;
mod matching;
mod path_env;
mod result_row;
mod settings;
mod settings_appearance;
mod settings_hotkey;
mod settings_start;
mod settings_view;
mod status;
mod status_job;
mod theme;
mod trigger;
mod window_ctl;
mod winkey;

use gpui::{
    App, AppContext, Bounds, Context, QuitMode, Window, WindowBounds, WindowKind, WindowOptions,
    px, size,
};

use commands::Store;
use launcher::Launcher;
use settings::Shared;
use theme::layout;

fn toggle(launcher: &mut Launcher, window: &mut Window, cx: &mut Context<Launcher>) {
    if window_ctl::is_shown(window) {
        launcher.hide(window);
    } else {
        launcher.on_shown(window, cx);
        window_ctl::show(window);
    }
}

fn main() {
    let requests = match instance::claim() {
        instance::Claim::First(requests) => requests,
        instance::Claim::Second => return,
    };
    gpui_platform::application()
        .with_quit_mode(QuitMode::Explicit)
        .run(move |cx: &mut App| {
            theme::install(cx);
            ui_kit_gpui::bind_keys(cx);
            let store = cx.new(|_| Store::load());
            let bounds = Bounds::centered(
                None,
                size(px(layout::WINDOW_WIDTH), px(layout::WINDOW_HEIGHT)),
                cx,
            );
            let launcher_store = store.clone();
            let handle = cx
                .open_window(
                    WindowOptions {
                        window_bounds: Some(WindowBounds::Windowed(bounds)),
                        titlebar: None,
                        kind: WindowKind::PopUp,
                        show: false,
                        focus: false,
                        ..Default::default()
                    },
                    |window, cx| {
                        window.on_window_should_close(cx, |window, _| {
                            window_ctl::hide(window);
                            false
                        });
                        cx.new(|cx| {
                            cx.observe_window_activation(
                                window,
                                |launcher: &mut Launcher, window, _| {
                                    if !window.is_window_active() {
                                        launcher.hide(window);
                                    }
                                },
                            )
                            .detach();
                            Launcher::new(launcher_store, window, cx)
                        })
                    },
                )
                .unwrap();

            let trigger = store.read(cx).trigger;
            let started = (!launcher_boot::isolated()).then(|| hotkey::spawn(trigger));
            let (hotkey, presses, error) = match started {
                Some(s) => (s.hotkey, Some(s.presses), s.error),
                None => (None, None, None),
            };
            let failed = error.is_some();
            cx.set_global(Shared {
                launcher: handle,
                store,
                hotkey,
                hotkey_error: error
                    .map(|e| format!("{e} Start this app again to open Settings.").into()),
                settings: None,
                env: None,
            });
            if let Some(presses) = presses {
                cx.spawn(async move |cx| {
                    while presses.recv_async().await.is_ok() {
                        let _ = handle.update(cx, toggle);
                    }
                })
                .detach();
            }
            if failed {
                settings::open(cx);
            }
            cx.spawn(async move |cx| {
                while requests.recv_async().await.is_ok() {
                    cx.update(settings::open);
                }
            })
            .detach();
            if launcher_boot::open_settings() {
                settings::open(cx);
            }
            if let Some(path) = launcher_boot::env_window() {
                env_window::open(path, cx);
            }
        });
}
