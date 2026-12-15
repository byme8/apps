use gpui::{Context, Entity, Window};
use ui_kit_gpui::text_field::{TextField, TextFieldEvent};

use super::changes::LeftMode;
use super::keys::{ClearSearch, FocusSearch};
use super::shell::{Pane, Shell, View};

impl Shell {
    pub fn on_log_filter_event(
        &mut self,
        _: &Entity<TextField>,
        e: &TextFieldEvent,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        match e {
            TextFieldEvent::Changed => self.apply_log_filter(cx),
            TextFieldEvent::Submit => self.focus_pane(Pane::Log, window, cx),
            TextFieldEvent::Cancel => {
                self.log_filter.update(cx, |f, cx| f.set_text("", cx));
                self.apply_log_filter(cx);
                self.focus_pane(Pane::Log, window, cx);
            }
        }
    }

    pub fn on_branch_filter_event(
        &mut self,
        _: &Entity<TextField>,
        e: &TextFieldEvent,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        match e {
            TextFieldEvent::Changed => self.refresh_branch_rows(cx),
            TextFieldEvent::Submit => self.use_branches(window, cx),
            TextFieldEvent::Cancel => {
                self.branch_filter.update(cx, |f, cx| f.set_text("", cx));
                self.refresh_branch_rows(cx);
                self.use_branches(window, cx);
            }
        }
    }

    fn apply_log_filter(&mut self, cx: &mut Context<Self>) {
        let text = self.log_filter.read(cx).text().to_owned();
        if self.log.set_query(&text) {
            self.reset_log_rows();
        }
        cx.notify();
    }

    pub fn focus_pane(&mut self, pane: Pane, window: &mut Window, cx: &mut Context<Self>) {
        self.pane = pane;
        window.focus(&self.focus, cx);
        cx.notify();
    }

    pub fn on_focus_search(
        &mut self,
        _: &FocusSearch,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if !self.chords_live() || self.repo.is_none() || self.changes.mode.in_work() {
            return;
        }
        let compare_pair = self.view == View::Compare && self.compare_refs.is_some();
        if compare_pair && self.pane != Pane::Branches {
            if let Some(compare) = self.compare.clone() {
                self.menu = None;
                compare.update(cx, |c, cx| c.focus_search(window, cx));
                cx.notify();
            }
            return;
        }
        let branch_filter = self.pane == Pane::Branches || self.view == View::Compare;
        if self.changes.mode == LeftMode::Repos && branch_filter {
            return;
        }
        self.menu = None;
        let field = if branch_filter {
            self.pane = Pane::Branches;
            self.branch_filter.clone()
        } else {
            self.log_filter.clone()
        };
        field.update(cx, |f, cx| {
            f.focus(window, cx);
            f.select_all(cx);
        });
        cx.notify();
    }

    pub fn on_clear_search(
        &mut self,
        _: &ClearSearch,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if self.menu.is_none() && self.close_overlay(window, cx) {
            return;
        }
        if !self.keys_live(window) {
            return;
        }
        if self.at_folder() {
            self.travel(false, window, cx);
            return;
        }
        let branch_text = !self.branch_filter.read(cx).text().is_empty();
        let log_text = !self.log_filter.read(cx).text().is_empty();
        if self.pane == Pane::Branches && branch_text {
            self.branch_filter.update(cx, |f, cx| f.set_text("", cx));
            self.refresh_branch_rows(cx);
        } else if self.view == View::Compare {
            self.view = View::Log;
        } else if log_text {
            self.log_filter.update(cx, |f, cx| f.set_text("", cx));
            self.apply_log_filter(cx);
        } else if self.branch_sel.len() > 1 {
            let focus = self.branch_sel.focus().cloned();
            if let Some(key) = focus {
                self.branch_sel.set_focus(key);
            }
        } else if self.changes.mode == LeftMode::Branches {
            self.travel(false, window, cx);
        }
        cx.notify();
    }
}
