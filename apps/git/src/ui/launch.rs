use std::ffi::OsString;
use std::path::PathBuf;

use gpui::{Context, Window, point, px};

use super::changes::LeftMode;
use super::shell::Shell;
use crate::git::repo;
use crate::open_windows::Wants;

const MENU_AT: (f32, f32) = (620.0, 170.0);

#[cfg(test)]
mod tests;

#[derive(Default)]
pub struct Launch {
    pub path: Option<PathBuf>,
    pub compare: Option<(String, String)>,
    pub compare_labels: Option<(String, String)>,
    pub select: Option<String>,
    pub popup: Option<String>,
    pub mode: Option<String>,
    pub message: Option<String>,
    pub history: Option<String>,
}

impl Launch {
    pub fn from_args(args: impl IntoIterator<Item = OsString>) -> Self {
        let mut launch = Launch::default();
        let mut args = args.into_iter();
        while let Some(arg) = args.next() {
            match arg.to_str() {
                Some("--compare") => {
                    let a = args.next().and_then(|a| a.into_string().ok());
                    let b = args.next().and_then(|b| b.into_string().ok());
                    launch.compare = a.zip(b);
                }
                Some("--select") => {
                    launch.select = args.next().and_then(|s| s.into_string().ok());
                }
                Some("--mode") => {
                    launch.mode = args.next().and_then(|s| s.into_string().ok());
                }
                Some("--message") => {
                    let text = args.next().and_then(|s| s.into_string().ok());
                    launch.message = text.map(|t| t.replace("\\n", "\n"));
                }
                Some("--popup") => {
                    launch.popup = args.next().and_then(|s| s.into_string().ok());
                }
                Some(flag) if flag.starts_with("--") => {}
                _ => {
                    launch.path.get_or_insert(PathBuf::from(arg));
                }
            }
        }
        launch
    }

    pub fn wants(&self) -> Option<Wants> {
        let mode = self.mode.as_deref();
        let is_plain = self.compare.is_none() && self.popup.is_none() && self.message.is_none();
        if !is_plain || !matches!(mode, None | Some("changes")) {
            return None;
        }
        let path = self.path.as_deref()?.canonicalize().ok()?;
        Some(Wants {
            root: repo::discover(&path).unwrap_or(path),
            shows_changes: mode.is_some(),
            select: self.select.clone(),
        })
    }
}

impl Shell {
    pub fn apply_launch(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.repo.is_none() || self.compare.is_none() {
            return;
        }
        if self.launch.mode.as_deref() == Some("changes") {
            self.launch_changes(window, cx);
            return;
        }
        if self.launch.mode.as_deref() == Some("repos") {
            self.launch.mode = None;
            self.launch.compare = None;
            self.back_to_folder(window, cx);
            return;
        }
        if self.launch.mode.as_deref() == Some("history") {
            self.launch.mode = None;
            self.launch.compare = None;
            self.launch.history = self.launch.select.take();
            self.set_left_mode(LeftMode::History, window, cx);
            return;
        }
        if self.launch.mode.as_deref() == Some("files") {
            self.launch.mode = None;
            self.launch.compare = None;
            self.set_left_mode(LeftMode::Files, window, cx);
            if let Some(path) = self.launch.select.take() {
                self.open_tab(super::tabs::TabKey::File(path), false, cx);
            }
            return;
        }
        if self.launch.popup.is_some() {
            self.launch.compare = None;
            self.apply_popup(window, cx);
        }
        let Some((a, b)) = self.launch.compare.take() else {
            return;
        };
        self.open_compare(a, b, window, cx);
        let Some(compare) = self.compare.clone() else {
            return;
        };
        let labels = self.launch.compare_labels.take();
        compare.update(cx, |view, _| view.labels = labels);
        if self.launch.select.is_none() {
            return;
        }
        cx.observe(&compare, |shell, compare, cx| {
            let Some(path) = shell.launch.select.clone() else {
                return;
            };
            if compare.update(cx, |view, cx| view.select_path(&path, cx)) {
                shell.launch.select = None;
            }
        })
        .detach();
        compare.update(cx, |_, cx| cx.notify());
    }

    fn launch_changes(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.launch.compare = None;
        if self.changes.mode != LeftMode::Changes {
            self.set_left_mode(LeftMode::Changes, window, cx);
        }
        if let Some(text) = self.launch.message.take() {
            self.changes
                .summary
                .update(cx, |f, cx| f.set_text(text, cx));
        }
        if !self.changes.loaded || self.meta_loading {
            return;
        }
        self.launch.mode = None;
        let path = self.launch.select.take();
        let key = self
            .changes
            .file_keys()
            .into_iter()
            .find(|k| Some(&k.path) == path.as_ref());
        if let Some(key) = key {
            self.select_change(key, cx);
        }
    }

    fn apply_popup(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.meta_loading || self.log.loading || self.log.len() < 2 {
            return;
        }
        let Some(popup) = self.launch.popup.take() else {
            return;
        };
        let at = point(px(MENU_AT.0), px(MENU_AT.1));
        match popup.as_str() {
            "picker" => self.open_picker(window, cx),
            "cleanup" => self.open_cleanup(window, cx),
            "log-menu" => {
                if let Some(i) = self.log.index(1) {
                    self.select_commit(i, cx);
                    self.open_log_menu(i, at, window, cx);
                }
            }
            "pull-menu" => self.open_pull_menu(at, window, cx),
            "repos" => self.open_repo_switch(window, cx),
            "flow" => self.open_flow(window, cx),
            "lsp" => {
                if !self.lsp_enabled(cx) {
                    self.toggle_lsp(cx);
                }
                self.open_lsp_popover(window, cx);
            }
            "file-menu" | "file-history" | "reset-history" | "restore" | "restore-all" => {
                if !self.launch_history_popup(&popup, window, cx) {
                    self.launch.popup = Some(popup);
                    window.request_animation_frame();
                }
            }
            "lsp-menu" => {
                if !self.launch_lsp_menu(window, cx) {
                    self.launch.popup = Some(popup);
                    window.request_animation_frame();
                }
            }
            "propagate" => {
                let locals = self.flow.locals.clone();
                let start = self.flow.flow().and_then(|f| {
                    let mut starts = locals
                        .iter()
                        .filter(|b| !f.targets(b, &locals, true).is_empty());
                    starts
                        .clone()
                        .find(|b| *b == "release")
                        .or_else(|| starts.next())
                        .cloned()
                });
                if let Some(start) = start {
                    self.open_propagate(start, window, cx);
                }
            }
            _ => {}
        }
    }
}
