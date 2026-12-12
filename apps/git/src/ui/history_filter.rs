use std::path::Path;

use gpui::{Context, ListOffset, Window, px};

use super::changes::LeftMode;
use super::dialogs::Dialog;
use super::history_rows::RowKey;
use super::shell::Shell;
use super::tabs::TabKey;

impl Shell {
    pub fn show_file_history(&mut self, path: String, window: &mut Window, cx: &mut Context<Self>) {
        self.history.filter = Some(path);
        self.open_section(LeftMode::History);
        self.set_left_mode(LeftMode::History, window, cx);
        self.rebuild_history(cx);
        if self.history_at().is_none() {
            self.history.sel = None;
        }
        self.history.list.scroll_to(ListOffset {
            item_ix: 0,
            offset_in_item: px(0.),
        });
    }

    pub fn clear_history_filter(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.history.filter = None;
        self.rebuild_history(cx);
        if self.history_at().is_none()
            && let Some(RowKey::File(step, _)) = self.history.sel
        {
            self.history.sel = Some(RowKey::Step(step));
        }
        if let Some(i) = self.history_at() {
            self.history.list.scroll_to_reveal_item(i);
        }
        window.focus(&self.history.focus, cx);
    }

    pub fn can_reset_history(&self) -> bool {
        let entry = self.repo.as_ref().and_then(|r| self.history.of(r));
        let failing = entry.is_some_and(|e| e.error.is_some());
        let recorded = self.open_history().is_some_and(|h| !h.steps.is_empty());
        !self.busy() && (failing || recorded)
    }

    pub fn ask_reset_history(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if let Some(root) = self.repo.clone().filter(|_| self.can_reset_history()) {
            self.ask(Dialog::ResetHistory(root), window, cx);
        }
    }

    pub fn reset_history(&mut self, root: &Path, window: &mut Window, cx: &mut Context<Self>) {
        self.close_overlay(window, cx);
        if self.busy() || self.repo.as_deref() != Some(root) {
            return;
        }
        self.history.forget(root);
        let tabs = &mut self.changes.tabs;
        tabs.back.retain(|k| !matches!(k, TabKey::Step(_)));
        let steps = tabs.list.iter().map(|t| t.key.clone());
        let steps = steps.filter(|k| matches!(k, TabKey::Step(_))).collect();
        self.close_tabs(steps, window, cx);
        self.rebuild_history(cx);
        self.load_meta(cx);
        window.focus(&self.history.focus, cx);
    }
}
