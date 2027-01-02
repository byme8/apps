use std::path::PathBuf;

#[cfg(target_os = "macos")]
use objc2::rc::Retained;
use tauri::{AppHandle, Manager, Theme, WebviewWindow};

use super::open;
use crate::desk::{Host, Question, QuitBy, Then, WindowName, aside};
use crate::link::change::Appearance;
use crate::links;
#[cfg(target_os = "macos")]
use crate::macos::{ask, choose_folder, clipboard, copied_files, quit_check};
use crate::repository::GitApp;

pub struct WindowHost {
    pub app: AppHandle,
    pub is_hidden: bool,
}

impl WindowHost {
    #[cfg(all(debug_assertions, target_os = "macos"))]
    pub fn has(&self, name: WindowName) -> bool {
        self.window(name).is_some()
    }

    fn window(&self, name: WindowName) -> Option<WebviewWindow> {
        self.app.get_webview_window(name.label())
    }
}

impl Host for WindowHost {
    fn wear(&self, appearance: Appearance) {
        let theme = match appearance {
            Appearance::System => None,
            Appearance::Light => Some(Theme::Light),
            Appearance::Dark => Some(Theme::Dark),
        };
        if let Some(window) = self.window(WindowName::Main) {
            let _ = window.set_theme(theme);
        }
    }

    fn come_forward(&self, window: WindowName) {
        #[cfg(target_os = "macos")]
        let _ = self.app.show();
        if let Some(window) = self.window(window) {
            let _ = window.unminimize();
            let _ = window.show();
            let _ = window.set_focus();
        }
    }

    fn copy(&self, text: String) {
        #[cfg(target_os = "macos")]
        let _ = self.app.run_on_main_thread(move || clipboard::copy(&text));
        #[cfg(not(target_os = "macos"))]
        drop(text);
    }

    #[cfg(target_os = "macos")]
    fn copy_secret(&self, text: String) {
        let _ = self.app.run_on_main_thread(move || clipboard::copy_secret(&text));
    }

    fn paste(&self, _: WindowName) {
        #[cfg(target_os = "macos")]
        let _ = self.app.run_on_main_thread(clipboard::paste);
    }

    fn choose_folder(&self, name: WindowName, then: Then<Option<PathBuf>>) {
        #[cfg(target_os = "macos")]
        if let Some(window) = self.window(name) {
            let _ = window
                .clone()
                .run_on_main_thread(move || match window.ns_window() {
                    Ok(native) => {
                        // SAFETY: Tauri hands out the live NSWindow of this window, and it is used
                        // only here, on the main thread, while `window` keeps it.
                        let native = unsafe { &*native.cast() };
                        choose_folder::choose_folder(native, then);
                    }
                    Err(_) => then(None),
                });
            return;
        }
        then(None);
    }

    fn copied_files(&self, then: Then<Vec<PathBuf>>) {
        #[cfg(target_os = "macos")]
        let _ = self
            .app
            .run_on_main_thread(move || then(copied_files::now()));
        #[cfg(not(target_os = "macos"))]
        then(Vec::new());
    }

    fn open_outside(&self, url: String) {
        links::open(url);
    }

    fn open_folder(&self, folder: PathBuf) {
        links::show_folder(folder);
    }

    fn open_changes(&self, app: GitApp) {
        aside("harness-git", move || app.show_changes());
    }

    fn open(&self, name: WindowName) {
        if self.window(name).is_some() {
            self.come_forward(name);
        } else {
            open::further(&self.app, name, self.is_hidden);
        }
    }

    fn close(&self, name: WindowName) {
        if let Some(window) = self.window(name) {
            let _ = window.destroy();
        }
    }

    fn ask(&self, question: Question, then: Then<bool>) {
        #[cfg(target_os = "macos")]
        if let Some(window) = self.window(WindowName::Main) {
            let _ = window.clone().run_on_main_thread(move || {
                let native = window.ns_window().ok();
                // SAFETY: Tauri hands out the live NSWindow of this window, on the main thread
                // and while `window` keeps it.
                let native = native.and_then(|native| unsafe { Retained::retain(native.cast()) });
                match native {
                    Some(native) => ask::ask(native, &question, then),
                    None => then(false),
                }
            });
            return;
        }
        let _ = question;
        then(false);
    }

    fn stop_asking(&self) {
        #[cfg(target_os = "macos")]
        let _ = self.app.run_on_main_thread(ask::stop_asking);
    }

    fn refuse_quit(&self) {
        #[cfg(target_os = "macos")]
        let _ = self.app.run_on_main_thread(|| {
            quit_check::answer(false);
        });
    }

    fn quit(&self, _: QuitBy) {
        let app = self.app.clone();
        let _ = self.app.run_on_main_thread(move || {
            #[cfg(target_os = "macos")]
            if quit_check::answer(true) {
                return;
            }
            app.exit(0);
        });
    }
}
