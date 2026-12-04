use gpui::{AnyElement, ClickEvent, Context, IntoElement, Window, div, list, prelude::*};
use ui_kit_gpui::columns::{ROW_HEIGHT, empty_note};
use ui_kit_gpui::scrollbar::scrollbar;
use ui_kit_gpui::selection::RowMark;
use ui_kit_gpui::table::{Disclosure, TreeRow, tree_row_marked};
use ui_kit_gpui::theme::palette;

use super::layout::hint_pill;
use super::nav_action::NavAction;
use super::shell::{Pane, Shell};
use super::workspace_status::status_cells;
use crate::recent;

const NAME_MIN_WIDTH: f32 = 96.0;

impl Shell {
    pub fn repos_pane(&mut self, cx: &mut Context<Self>) -> impl IntoElement + use<> {
        let p = palette();
        let Some(ws) = self.workspace.as_ref() else {
            return div().into_any_element();
        };
        let list_state = ws.list.clone();
        let rows = list(
            list_state.clone(),
            cx.processor(|shell: &mut Shell, i: usize, window, cx| shell.repo_row(i, window, cx)),
        )
        .flex_1()
        .min_h_0();
        let empty = ws
            .rows
            .is_empty()
            .then(|| empty_note("No repositories found."));
        div()
            .relative()
            .flex()
            .flex_col()
            .size_full()
            .bg(p.panel)
            .children(empty)
            .child(rows)
            .child(scrollbar("repos-bar", list_state))
            .into_any_element()
    }

    fn repo_row(&mut self, i: usize, window: &Window, cx: &mut Context<Self>) -> AnyElement {
        let Some(ws) = self.workspace.as_ref() else {
            return div().into_any_element();
        };
        let Some(r) = ws.row(i).cloned() else {
            return div().into_any_element();
        };
        let p = palette();
        let active = self.repo.as_ref().is_some_and(|a| recent::same(a, &r.path));
        let mark = match (
            ws.focus.as_ref() == Some(&r.path),
            self.pane == Pane::Branches && self.focus.is_focused(window),
        ) {
            (true, true) => RowMark::Focused,
            (true, false) => RowMark::Selected,
            _ => RowMark::Plain,
        };
        let disclosure = match (r.has_children, ws.collapsed.contains(&r.path)) {
            (false, _) => Disclosure::Leaf,
            (true, true) => Disclosure::Collapsed,
            (true, false) => Disclosure::Expanded,
        };
        let (branch, cells) = ws
            .status
            .get(&r.path)
            .map(status_cells)
            .map_or((None, Vec::new()), |(b, c)| (Some(b), c));
        let cells_width: f32 = cells.iter().map(|c| c.width).sum();
        let pill = branch.map(|b| hint_pill(b, cells_width));
        let row = TreeRow {
            name: r.label.clone().into(),
            depth: r.depth,
            disclosure,
            cells,
            selected: false,
            tooltip: r.path.display().to_string().into(),
            name_min_width: NAME_MIN_WIDTH,
        };
        let color = if active { p.accent } else { p.text };
        let this = cx.entity().downgrade();
        let toggle_path = r.path.clone();
        let toggle = move |_: &mut Window, cx: &mut gpui::App| {
            let _ = this.update(cx, |shell, cx| {
                shell.toggle_workspace_repo(&toggle_path, cx)
            });
        };
        let path = r.path.clone();
        tree_row_marked(("repo", i), row, mark, color, toggle)
            .relative()
            .children(pill)
            .on_click(cx.listener(move |shell, e: &ClickEvent, window, cx| {
                let open_branches = e.click_count() >= 2;
                shell.activate_workspace_repo(path.clone(), open_branches, window, cx);
                cx.notify();
            }))
            .into_any_element()
    }

    pub fn repos_nav(&mut self, action: NavAction, window: &mut Window, cx: &mut Context<Self>) {
        let Some(ws) = self.workspace.as_mut() else {
            return;
        };
        let len = ws.rows.len();
        if len == 0 {
            return;
        }
        let last = len - 1;
        let at = ws.focused_row();
        let page = (f32::from(ws.list.viewport_bounds().size.height) / ROW_HEIGHT).floor() as usize;
        let page = page.max(1);
        let focused = at.and_then(|i| ws.row(i)).cloned();
        let target = match action {
            NavAction::Up => Some(at.map_or(last, |i| i.saturating_sub(1))),
            NavAction::Down => Some(at.map_or(0, |i| (i + 1).min(last))),
            NavAction::Home => Some(0),
            NavAction::End => Some(last),
            NavAction::PageUp => Some(at.unwrap_or(0).saturating_sub(page)),
            NavAction::PageDown => Some((at.unwrap_or(0) + page).min(last)),
            NavAction::Expand | NavAction::Collapse => {
                let Some(r) = focused else {
                    return;
                };
                let open = action == NavAction::Expand;
                let collapsed = ws.collapsed.contains(&r.path);
                if r.has_children && collapsed == open {
                    ws.toggle(&r.path);
                    None
                } else if !open && r.depth > 0 {
                    at.and_then(|i| {
                        (0..i)
                            .rev()
                            .find(|&j| ws.row(j).is_some_and(|p| p.depth < r.depth))
                    })
                } else {
                    None
                }
            }
            NavAction::Open => {
                if let Some(r) = focused {
                    let open_branches = self.is_active_repo(&r.path);
                    self.activate_workspace_repo(r.path, open_branches, window, cx);
                }
                cx.notify();
                return;
            }
        };
        if let Some(i) = target {
            ws.focus = ws.row(i).map(|r| r.path.clone());
            ws.list.scroll_to_reveal_item(i);
        }
        cx.notify();
    }
}
