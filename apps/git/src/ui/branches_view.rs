use gpui::{
    AnyElement, ClickEvent, Context, IntoElement, MouseButton, MouseDownEvent, Window, div, list,
    prelude::*, px,
};
use ui_kit_gpui::columns::empty_note;
use ui_kit_gpui::glyph;
use ui_kit_gpui::scrollbar::scrollbar;
use ui_kit_gpui::selection::{Gesture, RowMark};
use ui_kit_gpui::table::{Cell, TreeRow, tree_row_marked};
use ui_kit_gpui::theme::{palette, space};
use ui_kit_gpui::widgets::{button, icon_button, tip};

use super::branches::{ALL_KEY, Leaf};
use super::changes::LeftMode;
use super::keys::{SEARCH_CONTEXT, SearchToList};
use super::layout::hint_pill;
use super::scroll_keep::ScrollKeep;
use super::shell::{Pane, Shell};

const TRACK_WIDTH: f32 = 72.0;
const NAME_MIN_WIDTH: f32 = 96.0;
const FILTER_PAD_Y: f32 = 4.0;

impl Shell {
    pub fn refresh_branch_rows(&mut self, cx: &mut Context<Self>) {
        self.branch_list.reset(0);
        self.update_branch_rows(cx);
    }

    pub fn update_branch_rows(&mut self, cx: &mut Context<Self>) {
        let filter = self.branch_filter.read(cx).text().to_owned();
        let keep = ScrollKeep::of(&self.branch_list, |i| {
            self.branch_rows.get(i).map(|r| r.key.clone())
        });
        self.branch_rows = self.tree.rows(&self.collapsed, &filter);
        keep.restore(
            &self.branch_list,
            self.branch_rows.iter().map(|r| r.key.clone()),
        );
        cx.notify();
    }

    pub fn branch_pane(&mut self, cx: &mut Context<Self>) -> impl IntoElement + use<> {
        let p = palette();
        let compare = self.selected_pair().map(|(a, b)| {
            button("compare-selected", "Compare", true)
                .hoverable_tooltip(tip("Compare the two selected branches"))
                .on_click(cx.listener(move |shell, _: &ClickEvent, window, cx| {
                    shell.open_compare(a.rev.clone(), b.rev.clone(), window, cx)
                }))
                .flex_none()
        });
        let top = div()
            .flex()
            .flex_none()
            .items_center()
            .gap(px(space::ITEM_X))
            .px(px(space::ITEM_X))
            .py(px(FILTER_PAD_Y))
            .child(
                div()
                    .key_context(SEARCH_CONTEXT)
                    .on_action(cx.listener(|shell, _: &SearchToList, window, cx| {
                        shell.use_branches(window, cx);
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
                    .hoverable_tooltip(tip("Branch actions: flow, clean up, checkout"))
                    .on_click(cx.listener(|s, e: &ClickEvent, w, cx| {
                        s.open_branch_actions(e.position(), w, cx)
                    })),
            );
        let loading = (self.meta_loading && self.branch_rows.len() <= 1)
            .then(|| empty_note("Loading branches..."))
            .or_else(|| {
                let filtered = !self.branch_filter.read(cx).text().trim().is_empty();
                (filtered && self.branch_rows.iter().all(|r| r.leaf.is_none()))
                    .then(|| empty_note("No branches match the filter."))
            });
        let rows = list(
            self.branch_list.clone(),
            cx.processor(|shell: &mut Shell, i: usize, window, cx| shell.branch_row(i, window, cx)),
        )
        .flex_1()
        .min_h_0();
        div()
            .flex()
            .flex_col()
            .size_full()
            .bg(p.sidebar)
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

    fn branch_row(&mut self, i: usize, window: &Window, cx: &mut Context<Self>) -> AnyElement {
        let Some(r) = self.branch_rows.get(i).cloned() else {
            return div().into_any_element();
        };
        let p = palette();
        let mut mark = self.branch_sel.mark(&r.key);
        let current = self.changes.mode == LeftMode::Branches && self.pane == Pane::Branches;
        if (!current || !self.focus.is_focused(window)) && mark == RowMark::Focused {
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
        let leaf = r.leaf.is_some();
        tree_row_marked(("branch", i), row, mark, color, toggle)
            .relative()
            .children(pill)
            .on_click(cx.listener(move |shell, e: &ClickEvent, window, cx| {
                shell.pane = Pane::Branches;
                if e.click_count() == 2 && e.modifiers() == Default::default() && leaf {
                    shell.enter_branch(&key, window, cx);
                    return;
                }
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
}
