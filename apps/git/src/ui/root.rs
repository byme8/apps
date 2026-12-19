use gpui::{Context, Div, Stateful, Window, div, point, prelude::*, px};
use ui_kit_gpui::double_tap::DoubleTap;
use ui_kit_gpui::focus::{TAB_ORDER_CONTEXT, focus_home, tab_order};
use ui_kit_gpui::selection::{self, ExtendDown, ExtendUp, ToggleFocused};
use ui_kit_gpui::table::CELL_PAD_X;

use super::changes::LeftMode;
use super::keys::{
    AskAgent, KEY_CONTEXT, NavigateBack, NavigateForward, NextChange, OpenBranchPicker,
    OpenRepoSwitcher, PreviousChange, Refresh, SearchActions, ShowBranches, ShowChanges,
    ShowCompare, ShowFiles, ShowHistory, ShowLog, ShowRepos, ToggleTerminal,
};
use super::shell::{Pane, Shell, View};

impl Shell {
    pub fn root(&self, cx: &mut Context<Self>) -> Stateful<Div> {
        let rows_stop = self.chrome.sidebar.folders || !self.changes.mode.in_work();
        let context = format!(
            "{KEY_CONTEXT} {TAB_ORDER_CONTEXT} {}",
            selection::KEY_CONTEXT
        );
        let root = focus_home(tab_order(div().id("shell")), &self.focus)
            .key_context(context.as_str())
            .track_focus(&self.focus.clone().tab_stop(rows_stop));
        let root = if self.chrome.sidebar.folders {
            self.start_actions(root, cx).on_action(cx.listener(
                |s, _: &super::keys::ClearSearch, w, cx| {
                    if !s.close_overlay(w, cx) && s.chords_live() {
                        s.travel(false, w, cx);
                    }
                },
            ))
        } else if self.repo.is_none() && self.workspace.is_none() {
            self.start_actions(root, cx)
        } else {
            self.tab_actions(self.nav_actions(root, cx), cx)
        };
        let shell = cx.entity().downgrade();
        let root = DoubleTap::listen(&self.chrome.search.tap, root, move |window, cx| {
            let _ = shell.update(cx, |s, cx| s.toggle_search(window, cx));
        });
        root.on_action(cx.listener(|shell, _: &Refresh, _, cx| shell.refresh(cx)))
            .on_action(
                cx.listener(|s, _: &ShowBranches, w, cx| s.chord_mode(LeftMode::Branches, w, cx)),
            )
            .on_action(
                cx.listener(|s, _: &ShowChanges, w, cx| s.chord_mode(LeftMode::Changes, w, cx)),
            )
            .on_action(cx.listener(|s, _: &ShowRepos, w, cx| s.chord_mode(LeftMode::Repos, w, cx)))
            .on_action(cx.listener(|s, _: &ShowFiles, w, cx| s.chord_mode(LeftMode::Files, w, cx)))
            .on_action(
                cx.listener(|s, _: &ShowHistory, w, cx| s.chord_mode(LeftMode::History, w, cx)),
            )
            .on_action(cx.listener(|s, _: &ShowLog, w, cx| s.chord_view(View::Log, w, cx)))
            .on_action(cx.listener(|s, _: &ShowCompare, w, cx| s.chord_view(View::Compare, w, cx)))
            .on_action(cx.listener(|s, _: &OpenBranchPicker, w, cx| {
                let others_closed =
                    s.ops.dialog.is_none() && s.menu.is_none() && s.switcher.is_none();
                let can_open = !s.busy() && s.repo.is_some() && !s.plain_folder();
                if others_closed && (s.chrome.picker.is_some() || can_open) {
                    s.open_picker(w, cx);
                }
            }))
            .on_action(cx.listener(|s, _: &OpenRepoSwitcher, w, cx| {
                let others_closed =
                    s.ops.dialog.is_none() && s.menu.is_none() && s.chrome.picker.is_none();
                let can_open = !s.busy() && s.repo_name().is_some();
                if others_closed && (s.switcher.is_some() || can_open) {
                    s.open_repo_switch(w, cx);
                }
            }))
            .on_action(cx.listener(|s, _: &AskAgent, w, cx| s.ask_agent(w, cx)))
            .on_action(cx.listener(|s, _: &SearchActions, w, cx| s.open_search_actions(w, cx)))
            .on_action(cx.listener(|s, _: &NavigateBack, w, cx| s.navigate(false, w, cx)))
            .on_action(cx.listener(|s, _: &NavigateForward, w, cx| s.navigate(true, w, cx)))
            .on_action(cx.listener(|s, _: &ToggleTerminal, w, cx| s.toggle_terminal(w, cx)))
            .on_action(cx.listener(|s, _: &NextChange, _, cx| s.step_diff_change(true, cx)))
            .on_action(cx.listener(|s, _: &PreviousChange, _, cx| s.step_diff_change(false, cx)))
            .on_action(cx.listener(|s, _: &ExtendUp, w, cx| s.extend_branches(-1, w, cx)))
            .on_action(cx.listener(|s, _: &ExtendDown, w, cx| s.extend_branches(1, w, cx)))
            .on_action(cx.listener(|s, _: &ToggleFocused, w, cx| s.toggle_focused_branch(w, cx)))
    }

    pub(super) fn chords_live(&self) -> bool {
        self.ops.dialog.is_none()
            && self.menu.is_none()
            && self.chrome.picker.is_none()
            && self.switcher.is_none()
            && self.chrome.search.open.is_none()
    }

    fn chord_mode(&mut self, mode: LeftMode, window: &mut Window, cx: &mut Context<Self>) {
        if !self.chords_live() {
            return;
        }
        if mode == LeftMode::Repos {
            self.navigate_level(Some(mode), window, cx);
            return;
        }
        cx.notify();
        if self.at_folder() {
            let focused = self.workspace.as_ref().and_then(|w| w.focus.clone());
            if let Some(path) = focused {
                self.enter_repo(path, Some(mode), None, window, cx);
            }
            return;
        }
        if self.repo.is_some() {
            self.set_left_mode(mode, window, cx);
        }
    }

    fn chord_view(&mut self, view: View, window: &mut Window, cx: &mut Context<Self>) {
        if !self.chords_live() || self.repo.is_none() || self.plain_folder() {
            return;
        }
        if self.changes.mode != LeftMode::Branches || self.chrome.sidebar.folders {
            self.set_left_mode(LeftMode::Branches, window, cx);
        }
        self.show_view(view, cx);
    }

    fn step_diff_change(&mut self, forward: bool, cx: &mut Context<Self>) {
        if let Some(pane) = self.active_diff_pane(cx).filter(|_| self.chords_live()) {
            pane.update(cx, |d, cx| d.step_change(forward, cx));
        }
    }

    pub fn open_log_menu_at_selection(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(row) = self.log.selected_row() else {
            return;
        };
        let Some(index) = self.log.index(row) else {
            return;
        };
        let at = self.log_list.bounds_for_item(row).map_or_else(
            || window.mouse_position(),
            |b| b.bottom_left() + point(px(CELL_PAD_X), px(0.)),
        );
        self.pane = Pane::Log;
        self.open_log_menu(index, at, window, cx);
    }
}
