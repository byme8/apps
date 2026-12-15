#![windows_subsystem = "windows"]

#[cfg(target_os = "windows")]
mod apps;
#[cfg(not(target_os = "windows"))]
#[path = "apps_mac.rs"]
mod apps;
#[cfg(target_os = "windows")]
mod autostart;
#[cfg(not(target_os = "windows"))]
#[path = "autostart_mac.rs"]
mod autostart;
mod brand;
#[cfg(target_os = "windows")]
mod bt_audio;
#[cfg(not(target_os = "windows"))]
#[path = "bt_audio_mac.rs"]
mod bt_audio;
mod command_dialog;
mod command_dialog_kind;
mod command_dialog_view;
mod commands;
mod env_editor;
mod env_list;
mod env_path;
#[cfg(target_os = "windows")]
mod env_vars;
#[cfg(not(target_os = "windows"))]
#[path = "env_vars_mac.rs"]
mod env_vars;
mod env_window;
mod fixture;
#[cfg(target_os = "windows")]
mod hotkey;
#[cfg(not(target_os = "windows"))]
#[path = "hotkey_mac.rs"]
mod hotkey;
mod icon_pixels;
#[cfg(target_os = "windows")]
mod icons;
#[cfg(not(target_os = "windows"))]
#[path = "icons_mac.rs"]
mod icons;
#[cfg(target_os = "windows")]
mod instance;
#[cfg(not(target_os = "windows"))]
#[path = "instance_mac.rs"]
mod instance;
mod item;
mod keys;
#[cfg(target_os = "windows")]
mod launch;
#[cfg(not(target_os = "windows"))]
#[path = "launch_mac.rs"]
mod launch;
mod launcher;
mod launcher_audio;
mod launcher_boot;
mod launcher_frame;
mod launcher_list;
mod launcher_menu;
mod launcher_results;
mod launcher_status;
mod matching;
mod mic_test;
mod path_env;
mod photo;
mod result_row;
mod settings;
mod settings_appearance;
mod settings_hotkey;
mod settings_start;
mod settings_view;
#[cfg(test)]
mod snapshot_entry;
mod status;
mod status_job;
mod theme;
mod trigger;
#[cfg(target_os = "windows")]
mod webcam;
#[cfg(not(target_os = "windows"))]
#[path = "webcam_mac.rs"]
mod webcam;
mod webcam_frame;
mod webcam_window;
mod webcam_window_feed;
mod webcam_window_mic;
mod webcam_window_picker;
mod webcam_window_view;
#[cfg(target_os = "windows")]
mod window_ctl;
#[cfg(not(target_os = "windows"))]
#[path = "window_ctl_mac.rs"]
mod window_ctl;
#[cfg(target_os = "windows")]
mod winkey;

use gpui::{
    App, AppContext, Bounds, Context, Entity, QuitMode, Window, WindowBounds, WindowKind,
    WindowOptions, px, size,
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

pub fn setup(cx: &mut App) {
    theme::install(cx);
    ui_kit_gpui::bind_keys(cx);
}

pub fn launcher_root(store: Entity<Store>, window: &mut Window, cx: &mut App) -> Entity<Launcher> {
    window.on_window_should_close(cx, |window, _| {
        window_ctl::hide(window);
        false
    });
    cx.new(|cx| {
        cx.observe_window_activation(window, |launcher: &mut Launcher, window, _| {
            if !window.is_window_active() && !fixture::active() {
                launcher.hide(window);
            }
        })
        .detach();
        Launcher::new(store, window, cx)
    })
}

fn main() {
    ui_kit_gpui::login_env::adopt();
    let requests = match fixture::active() {
        true => flume::unbounded().1,
        false => match instance::claim() {
            instance::Claim::First(requests) => requests,
            instance::Claim::Second => return,
        },
    };
    gpui_platform::application()
        .with_quit_mode(QuitMode::Explicit)
        .run(move |cx: &mut App| {
            window_ctl::keep_out_of_dock();
            setup(cx);
            let store = cx.new(|_| match fixture::active() {
                true => fixture::store(),
                false => Store::load(),
            });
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
                    |window, cx| launcher_root(launcher_store, window, cx),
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
                webcam: None,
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
            if launcher_boot::webcam_window() {
                webcam_window::open(cx);
            }
        });
}
