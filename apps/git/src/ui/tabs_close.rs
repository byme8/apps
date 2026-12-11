use std::path::Path;

use gpui::{Context, Window};

use super::dialogs::Dialog;
use super::shell::Shell;
use super::tabs::TabKey;
use super::tabs_open::is_dirty;

impl Shell {
    pub fn close_tabs(&mut self, keys: Vec<TabKey>, window: &mut Window, cx: &mut Context<Self>) {
        let tabs = &self.changes.tabs;
        let open = keys
            .into_iter()
            .filter_map(|k| tabs.find(&k).map(|i| (k, i)));
        let app: &gpui::App = cx;
        let (dirty, clean): (Vec<_>, Vec<_>) =
            open.partition(|(_, i)| is_dirty(&tabs.list[*i], app));
        let clean: Vec<TabKey> = clean.into_iter().map(|(k, _)| k).collect();
        self.changes.tabs.remove(&clean);
        self.tab_changed(cx);
        let mut dirty = dirty.into_iter().map(|(k, _)| k);
        if let Some(key) = dirty.next() {
            let path = key.path().to_owned();
            let rest = dirty.collect();
            self.ask(Dialog::CloseTab { key, path, rest }, window, cx);
        }
    }

    pub fn close_tab_at(&mut self, i: usize, window: &mut Window, cx: &mut Context<Self>) {
        if let Some(key) = self.changes.tabs.list.get(i).map(|t| t.key.clone()) {
            self.close_tabs(vec![key], window, cx);
        }
    }

    pub fn answer_close_tab(&mut self, save: bool, window: &mut Window, cx: &mut Context<Self>) {
        let Some(Dialog::CloseTab { key, rest, .. }) = &self.ops.dialog else {
            return;
        };
        let (key, rest) = (key.clone(), rest.clone());
        self.close_overlay(window, cx);
        let tabs = &self.changes.tabs;
        let pane = tabs.find(&key).and_then(|i| tabs.list[i].pane.clone());
        if save && let Some(pane) = pane {
            let saved = pane.update(cx, |p, cx| p.save(cx));
            if !saved {
                return cx.notify();
            }
            self.refresh(cx);
        }
        self.changes.tabs.remove(&[key]);
        self.tab_changed(cx);
        if !rest.is_empty() {
            self.close_tabs(rest, window, cx);
        }
    }

    pub fn repo_relative(&self, path: &Path) -> Option<String> {
        let repo = self.repo.as_ref()?;
        let rel = path
            .strip_prefix(repo)
            .ok()
            .map(Path::to_path_buf)
            .or_else(|| {
                let canonical = std::fs::canonicalize(repo).ok()?;
                let path = std::fs::canonicalize(path).ok()?;
                path.strip_prefix(canonical).ok().map(Path::to_path_buf)
            })?;
        Some(rel.to_string_lossy().replace('\\', "/"))
    }
}
