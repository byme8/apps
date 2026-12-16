use std::path::PathBuf;

use gpui::{AnyElement, ClickEvent, Context, FontWeight, MouseButton, Window, div, prelude::*, px};
use ui_kit_gpui::glyph;
use ui_kit_gpui::selection::RowMark;
use ui_kit_gpui::table::{Disclosure, RowExtras, TreeRow, tree_row_marked, tree_row_tagged};
use ui_kit_gpui::theme::{self, palette, space, text};
use ui_kit_gpui::widgets::{icon_button, tip};

use super::shell::Shell;
use super::start_screen::REPO_ROW_HEIGHT;
use super::start_tree::Row;

const LEAF_NAME_MIN_WIDTH: f32 = 120.0;

fn mark(selected: bool) -> RowMark {
    if selected {
        RowMark::Focused
    } else {
        RowMark::Plain
    }
}

impl Shell {
    pub fn start_row(&mut self, n: usize, row: &Row, cx: &mut Context<Self>) -> AnyElement {
        let selected = self.start_selected(row);
        match row {
            Row::Folder {
                key,
                shown,
                label,
                depth,
                open,
                ..
            } => {
                let row = TreeRow {
                    name: label.clone().into(),
                    depth: *depth,
                    disclosure: if *open {
                        Disclosure::Expanded
                    } else {
                        Disclosure::Collapsed
                    },
                    cells: Vec::new(),
                    selected,
                    tooltip: shown.clone().into(),
                    name_min_width: LEAF_NAME_MIN_WIDTH,
                };
                self.start_folder_row(n, key, row, cx)
            }
            Row::Leaf { index, depth, .. } => self.start_leaf_row(*index, *depth, selected, cx),
        }
    }

    fn start_folder_row(
        &self,
        n: usize,
        key: &str,
        row: TreeRow,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let selected = row.selected;
        let this = cx.entity().downgrade();
        let toggle_key = key.to_owned();
        let toggle = move |_: &mut Window, cx: &mut gpui::App| {
            let _ = this.update(cx, |shell, cx| shell.toggle_start_folder(&toggle_key, cx));
        };
        let key = key.to_owned();
        tree_row_marked(
            ("start-folder", n),
            row,
            mark(selected),
            palette().text_dim,
            toggle,
        )
        .cursor_pointer()
        .on_click(cx.listener(move |shell, _: &ClickEvent, _, cx| {
            shell.start.sel_folder = Some(key.clone());
            shell.toggle_start_folder(&key, cx);
        }))
        .into_any_element()
    }

    fn start_leaf_row(
        &mut self,
        i: usize,
        depth: usize,
        selected: bool,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let p = palette();
        let r = &self.recent[i];
        let missing = !r.exists();
        let path: PathBuf = r.path.clone();
        let remove = icon_button(("recent-remove", i), glyph::X, Some(p.text_dim), true)
            .hoverable_tooltip(tip("Remove from the list"))
            .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
            .on_click(cx.listener(move |shell, _: &ClickEvent, _, cx| {
                cx.stop_propagation();
                shell.forget(&path, cx);
            }));
        let row = TreeRow {
            name: r.name().into(),
            depth,
            disclosure: Disclosure::Leaf,
            cells: Vec::new(),
            selected,
            tooltip: r.shown().into(),
            name_min_width: LEAF_NAME_MIN_WIDTH,
        };
        let path = r.path.clone();
        let identity = self.identity_cell(i, &path, cx);
        let trail = div()
            .flex()
            .flex_none()
            .items_center()
            .gap(px(space::ITEM_X))
            .font_weight(FontWeight::NORMAL)
            .when(missing, |d| {
                d.child(
                    div()
                        .text_size(px(text::SMALL))
                        .text_color(p.text_dim)
                        .child("missing"),
                )
            })
            .children(identity)
            .child(remove);
        let extras = RowExtras {
            tag: None,
            trail: Some(trail.into_any_element()),
        };
        let name_color = if missing { p.text_dim } else { p.text };
        let highlight = Default::default();
        let noop = |_: &mut Window, _: &mut gpui::App| {};
        tree_row_tagged(
            ("recent", i),
            row,
            extras,
            mark(selected),
            name_color,
            highlight,
            noop,
        )
        .h(px(REPO_ROW_HEIGHT))
        .font_weight(theme::STRONG)
        .cursor_pointer()
        .on_click(cx.listener(move |shell, _: &ClickEvent, _, cx| shell.open_recent(i, cx)))
        .into_any_element()
    }
}
