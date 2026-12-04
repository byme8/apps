use gpui::{
    AnyElement, ClickEvent, Context, IntoElement, MouseButton, MouseDownEvent, Window, div, list,
    prelude::*, px,
};
use ui_kit_gpui::columns::empty_note;
use ui_kit_gpui::glyph;
use ui_kit_gpui::scrollbar::scrollbar;
use ui_kit_gpui::selection::{Gesture, RowMark};
use ui_kit_gpui::table::{Cell, Disclosure, TreeRow, tree_row_marked};
use ui_kit_gpui::theme::{palette, space};
use ui_kit_gpui::widgets::{button, icon_button, tip};

use super::branches::{ALL_KEY, Leaf};
use super::keys::{SEARCH_CONTEXT, SearchToList};
use super::layout::hint_pill;
use super::shell::{Pane, Shell, View};
use crate::git::log::LogScope;

const TRACK_WIDTH: f32 = 72.0;
const NAME_MIN_WIDTH: f32 = 96.0;

impl Shell {
    pub fn refresh_branch_rows(&mut self, cx: &mut Context<Self>) {
        let filter = self.branch_filter.read(cx).text().to_owned();
        self.branch_rows = self.tree.rows(&self.collapsed, &filter);
        self.branch_list.reset(self.branch_rows.len());
        self.uniform(&self.branch_list.clone());
        cx.notify();
    }

    pub fn branch_pane(&mut self, cx: &mut Context<Self>) -> impl IntoElement + use<> {
        let p = palette();
        let pair = self.selected_pair();
        let compare = pair.map(|(a, b)| {
            button("compare-selected", "Compare", true)
                .flex_none()
                .on_click(cx.listener(move |shell, _: &ClickEvent, window, cx| {
                    shell.open_compare(a.rev.clone(), b.rev.clone(), window, cx)
                }))
        });
        let top = div()
            .flex()
            .flex_none()
            .items_center()
            .gap(px(space::ITEM_X))
            .p(px(space::ITEM_X))
            .border_b_1()
            .border_color(p.line)
            .child(
                div()
                    .key_context(SEARCH_CONTEXT)
                    .on_action(cx.listener(|shell, _: &SearchToList, window, cx| {
                        shell.pane = Pane::Branches;
                        window.focus(&shell.focus, cx);
                    }))
                    .flex_1()
                    .min_w_0()
                    .child(self.branch_filter.clone()),
            )
            .children(compare)
            .child(
                icon_button("branch-actions", glyph::LIST, Some(p.text_dim), true)
                    .flex_none()
                    .relative()
                    .child(self.branch_actions_probe())
                    .tooltip(tip("Branch actions: flow, clean up"))
                    .on_click(cx.listener(|s, e: &ClickEvent, w, cx| {
                        s.open_branch_actions(e.position(), w, cx)
                    })),
            );
        let loading = (self.meta_loading && self.branch_rows.len() <= 1)
            .then(|| empty_note("Loading branches..."));
        let rows = list(
            self.branch_list.clone(),
            cx.processor(|shell: &mut Shell, i: usize, _, cx| shell.branch_row(i, cx)),
        )
        .flex_1()
        .min_h_0();
        div()
            .flex()
            .flex_col()
            .size_full()
            .bg(p.panel)
            .child(top)
            .child(
                div()
                    .relative()
                    .flex()
                    .flex_col()
                    .flex_1()
                    .min_h_0()
                    .children(loading)
                    .child(rows)
                    .child(scrollbar("branches-bar", self.branch_list.clone())),
            )
    }

    fn branch_row(&mut self, i: usize, cx: &mut Context<Self>) -> AnyElement {
        let Some(r) = self.branch_rows.get(i).cloned() else {
            return div().into_any_element();
        };
        let p = palette();
        let mut mark = self.branch_sel.mark(&r.key);
        if self.pane != Pane::Branches && mark == RowMark::Focused {
            mark = RowMark::Selected;
        }
        let color = match &r.leaf {
            Some(l) if l.is_head => p.accent,
            _ if r.section || r.key == ALL_KEY => p.text_strong,
            _ => p.text,
        };
        let cells: Vec<Cell> = r
            .leaf
            .as_ref()
            .and_then(Leaf::tracking)
            .map(|t| Cell {
                number: t.into(),
                unit: "".into(),
                color: if r.leaf.as_ref().is_some_and(|l| l.gone) {
                    p.text_dim
                } else {
                    p.text
                },
                width: TRACK_WIDTH,
                unit_slot: Some(0.0),
                tooltip: None,
            })
            .into_iter()
            .collect();
        let mut tooltip = r
            .leaf
            .as_ref()
            .map_or_else(|| r.label.clone(), Leaf::tooltip);
        let mut flow_hint = None;
        if let Some((tip, hint)) = r.leaf.as_ref().and_then(|l| self.flow_badge(l)) {
            tooltip = format!("{tooltip}\n{tip}");
            flow_hint = hint;
        }
        let cells_width: f32 = cells.iter().map(|c| c.width).sum();
        let pill = flow_hint.map(|hint| hint_pill(hint, cells_width));
        let key = r.key.clone();
        let this = cx.entity().downgrade();
        let toggle = move |_: &mut Window, cx: &mut gpui::App| {
            let _ = this.update(cx, |shell, cx| shell.toggle_folder(&key, cx));
        };
        let row = TreeRow {
            name: r.label.clone().into(),
            depth: r.depth,
            disclosure: r.disclosure,
            cells,
            selected: false,
            tooltip: tooltip.into(),
            name_min_width: NAME_MIN_WIDTH,
        };
        let key = r.key.clone();
        let menu_key = r.key.clone();
        tree_row_marked(("branch", i), row, mark, color, toggle)
            .relative()
            .children(pill)
            .on_click(cx.listener(move |shell, e: &ClickEvent, window, cx| {
                shell.pane = Pane::Branches;
                shell.click_branch(
                    &key,
                    Gesture::from_click(&e.modifiers()),
                    e.click_count(),
                    cx,
                );
                window.focus(&shell.focus, cx);
            }))
            .on_mouse_down(
                MouseButton::Right,
                cx.listener(move |shell, e: &MouseDownEvent, window, cx| {
                    shell.pane = Pane::Branches;
                    if !shell.branch_sel.contains(&menu_key) {
                        shell.branch_sel.set_focus(menu_key.clone());
                    }
                    window.focus(&shell.focus, cx);
                    shell.open_branch_menu(&menu_key, e.position, window, cx);
                }),
            )
            .into_any_element()
    }

    fn leaf_keys(&self) -> Vec<String> {
        self.branch_rows
            .iter()
            .filter(|r| r.leaf.is_some())
            .map(|r| r.key.clone())
            .collect()
    }

    fn click_branch(&mut self, key: &str, gesture: Gesture, clicks: usize, cx: &mut Context<Self>) {
        let key = key.to_string();
        let leaf = self
            .branch_rows
            .iter()
            .any(|r| r.key == key && r.leaf.is_some());
        match gesture {
            Gesture::Toggle if leaf => {
                self.branch_sel.toggle(&self.leaf_keys(), &key);
            }
            Gesture::Extend if leaf => {
                self.branch_sel.extend_to(&self.leaf_keys(), &key);
            }
            _ => {
                self.branch_sel.set_focus(key.clone());
                let folder = self
                    .branch_rows
                    .iter()
                    .any(|r| r.key == key && r.disclosure != Disclosure::Leaf);
                if folder && clicks == 2 {
                    self.toggle_folder(&key, cx);
                } else {
                    self.activate_branch(&key, cx);
                }
            }
        }
        cx.notify();
    }

    pub fn toggle_folder(&mut self, key: &str, cx: &mut Context<Self>) {
        if !self.collapsed.remove(key) {
            self.collapsed.insert(key.to_string());
        }
        self.save_collapsed(cx);
        self.refresh_branch_rows(cx);
    }

    pub fn activate_branch(&mut self, key: &str, cx: &mut Context<Self>) {
        let scope = if key == ALL_KEY {
            LogScope::All
        } else if let Some(leaf) = self
            .branch_rows
            .iter()
            .find(|r| r.key == key)
            .and_then(|r| r.leaf.as_ref())
        {
            LogScope::Revs(vec![leaf.rev.clone()])
        } else {
            return;
        };
        self.view = View::Log;
        if self.scope_key != key {
            self.scope_key = key.to_string();
            self.load_log(scope, cx);
        }
    }
}
