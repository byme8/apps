use gpui::{Context, Div, Stateful, Window, point, prelude::*, px};
use ui_kit_gpui::columns::ROW_HEIGHT;
use ui_kit_gpui::table::{CELL_PAD_X, Disclosure};

use super::changes::LeftMode;
use super::keys::{
    Collapse, Down, End, Expand, Home, NextPane, Open, OpenMenu, PageDown, PageUp, PreviousPane, Up,
};
use super::nav_action::NavAction;
use super::shell::{Pane, Shell, View};

const PANES: [Pane; 3] = [Pane::Branches, Pane::Log, Pane::Files];
const MENU_INSET: f32 = CELL_PAD_X;

enum Step {
    By(isize),
    Page(isize),
    First,
    Last,
}

fn target(current: Option<usize>, len: usize, step: Step, page: usize) -> Option<usize> {
    let last = len.checked_sub(1)?;
    let from = current.map(|c| c as isize);
    let next = match step {
        Step::First => 0,
        Step::Last => last as isize,
        Step::By(d) => from.map_or(if d > 0 { 0 } else { last as isize }, |f| f + d),
        Step::Page(d) => from.unwrap_or(0) + d * page.max(1) as isize,
    };
    Some(next.clamp(0, last as isize) as usize)
}

impl Shell {
    pub fn keys_live(&self, window: &Window) -> bool {
        self.focus.is_focused(window)
            && self.menu.is_none()
            && self.ops.dialog.is_none()
            && self.chrome.picker.is_none()
            && self.switcher.is_none()
    }

    pub fn nav_actions(&self, root: Stateful<Div>, cx: &mut Context<Self>) -> Stateful<Div> {
        root.on_action(cx.listener(|s, _: &Up, w, cx| s.nav(NavAction::Up, w, cx)))
            .on_action(cx.listener(|s, _: &Down, w, cx| s.nav(NavAction::Down, w, cx)))
            .on_action(cx.listener(|s, _: &Home, w, cx| s.nav(NavAction::Home, w, cx)))
            .on_action(cx.listener(|s, _: &End, w, cx| s.nav(NavAction::End, w, cx)))
            .on_action(cx.listener(|s, _: &PageUp, w, cx| s.nav(NavAction::PageUp, w, cx)))
            .on_action(cx.listener(|s, _: &PageDown, w, cx| s.nav(NavAction::PageDown, w, cx)))
            .on_action(cx.listener(|s, _: &Expand, w, cx| s.nav(NavAction::Expand, w, cx)))
            .on_action(cx.listener(|s, _: &Collapse, w, cx| s.nav(NavAction::Collapse, w, cx)))
            .on_action(cx.listener(|s, _: &Open, w, cx| s.nav(NavAction::Open, w, cx)))
            .on_action(cx.listener(Self::on_open_menu))
            .on_action(cx.listener(|s, _: &NextPane, w, cx| {
                if s.chords_live() {
                    s.cycle_pane(1, w, cx)
                }
            }))
            .on_action(cx.listener(|s, _: &PreviousPane, w, cx| {
                if s.chords_live() {
                    s.cycle_pane(-1, w, cx)
                }
            }))
            .on_action(cx.listener(Self::on_focus_search))
            .on_action(cx.listener(Self::on_clear_search))
    }

    fn page_rows(list: &gpui::ListState) -> usize {
        (f32::from(list.viewport_bounds().size.height) / ROW_HEIGHT).floor() as usize
    }

    fn nav(&mut self, action: NavAction, window: &mut Window, cx: &mut Context<Self>) {
        if !self.keys_live(window) {
            cx.propagate();
            return;
        }
        if self.changes.mode.in_work() || (self.pane == Pane::Branches && !self.list_shown()) {
            return;
        }
        if self.changes.mode == LeftMode::Repos && self.pane == Pane::Branches {
            self.repos_nav(action, window, cx);
            return;
        }
        if self.view == View::Compare && self.pane != Pane::Branches {
            if let Some(compare) = self.compare.clone() {
                compare.update(cx, |view, cx| view.nav(action, window, cx));
            }
            return;
        }
        match action {
            NavAction::Up => self.step(Step::By(-1), cx),
            NavAction::Down => self.step(Step::By(1), cx),
            NavAction::Home => self.step(Step::First, cx),
            NavAction::End => self.step(Step::Last, cx),
            NavAction::PageUp => self.step(Step::Page(-1), cx),
            NavAction::PageDown => self.step(Step::Page(1), cx),
            NavAction::Expand => self.expand(true, cx),
            NavAction::Collapse => self.expand(false, cx),
            NavAction::Open => self.open(cx),
        }
    }

    fn step(&mut self, step: Step, cx: &mut Context<Self>) {
        match (self.pane, self.view) {
            (Pane::Branches, _) => {
                let current = self
                    .branch_sel
                    .focus()
                    .and_then(|k| self.branch_rows.iter().position(|r| &r.key == k));
                let page = Self::page_rows(&self.branch_list);
                if let Some(i) = target(current, self.branch_rows.len(), step, page) {
                    self.branch_sel.set_focus(self.branch_rows[i].key.clone());
                    self.branch_list.scroll_to_reveal_item(i);
                }
            }
            (_, View::Compare) => {}
            (Pane::Log, _) => {
                let page = Self::page_rows(&self.log_list);
                let row = target(self.log.selected_row(), self.log.len(), step, page);
                if let Some(i) = row.and_then(|r| self.log.index(r)) {
                    self.select_commit(i, cx);
                    self.reveal_commit();
                }
            }
            (Pane::Files, _) => {
                let len = self.details.ready().map_or(0, |d| d.files.len());
                let page = Self::page_rows(&self.files_list);
                if let Some(i) = target(self.file_sel, len, step, page) {
                    self.select_file(i, cx);
                }
            }
        }
        cx.notify();
    }

    fn focused_branch(&self) -> Option<usize> {
        let key = self.branch_sel.focus()?;
        self.branch_rows.iter().position(|r| &r.key == key)
    }

    fn expand(&mut self, open: bool, cx: &mut Context<Self>) {
        if self.pane != Pane::Branches {
            return;
        }
        let Some(i) = self.focused_branch() else {
            return;
        };
        let row = &self.branch_rows[i];
        let wants = if open {
            Disclosure::Collapsed
        } else {
            Disclosure::Expanded
        };
        if row.disclosure == wants {
            let key = row.key.clone();
            self.toggle_folder(&key, cx);
        } else if open && row.disclosure == Disclosure::Expanded {
            let child = self.branch_rows.get(i + 1).filter(|c| c.depth > row.depth);
            if let Some(key) = child.map(|c| c.key.clone()) {
                self.branch_sel.set_focus(key);
                self.branch_list.scroll_to_reveal_item(i + 1);
                cx.notify();
            }
        } else if !open && row.depth > 0 {
            let parent = self.branch_rows[..i]
                .iter()
                .rposition(|r| r.depth < row.depth);
            if let Some(p) = parent {
                self.branch_sel.set_focus(self.branch_rows[p].key.clone());
                self.branch_list.scroll_to_reveal_item(p);
                cx.notify();
            }
        }
    }

    fn open(&mut self, cx: &mut Context<Self>) {
        match self.pane {
            Pane::Branches => {
                if let Some(key) = self.branch_sel.focus().cloned() {
                    self.activate_branch(&key, cx);
                }
            }
            Pane::Log if self.view == View::Log && self.file_sel.is_some() => {
                self.pane = Pane::Files
            }
            _ => {}
        }
        cx.notify();
    }

    fn on_open_menu(&mut self, _: &OpenMenu, window: &mut Window, cx: &mut Context<Self>) {
        if self.changes.mode.in_work() && self.chords_live() {
            return self.file_menu_at_selection(window, cx);
        }
        if !self.keys_live(window) || self.changes.mode.in_work() {
            return;
        }
        if self.pane == Pane::Log && self.view == View::Log {
            self.open_log_menu_at_selection(window, cx);
            return;
        }
        if self.pane != Pane::Branches || !self.list_shown() {
            return;
        }
        if self.changes.mode == LeftMode::Repos {
            return self.repo_menu_at_focus(window, cx);
        }
        if let Some(key) = self.branch_sel.focus().cloned() {
            let at = self
                .focused_branch()
                .and_then(|i| self.branch_list.bounds_for_item(i))
                .map_or_else(
                    || window.mouse_position(),
                    |b| b.bottom_left() + point(px(MENU_INSET), px(0.)),
                );
            self.open_branch_menu(&key, at, window, cx);
        }
    }

    fn cycle_pane(&mut self, delta: isize, window: &mut Window, cx: &mut Context<Self>) {
        if self.changes.mode.in_work() {
            self.open_section(self.changes.mode);
            self.focus_work(window, cx);
            cx.notify();
            return;
        }
        if self.changes.mode == LeftMode::Repos {
            self.focus_pane(Pane::Branches, window, cx);
            return;
        }
        if self.view == View::Compare
            && let Some(compare) = self.compare.clone()
        {
            let on_branches = self.pane == Pane::Branches;
            let to_branches = compare.update(cx, |c, cx| c.cycle_list(on_branches, delta, cx));
            let pane = if to_branches {
                Pane::Branches
            } else {
                Pane::Log
            };
            self.focus_pane(pane, window, cx);
            return;
        }
        let usable: Vec<Pane> = PANES
            .into_iter()
            .filter(|p| *p != Pane::Files || self.view == View::Log)
            .collect();
        let at = usable.iter().position(|p| *p == self.pane).unwrap_or(0) as isize;
        let next = (at + delta).rem_euclid(usable.len() as isize) as usize;
        self.focus_pane(usable[next], window, cx);
    }
}
