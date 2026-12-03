use gpui::{AnyElement, Context, Rgba, SharedString, Window, div, list, prelude::*, px};
use ui_kit_gpui::scrollbar::scrollbar;
use ui_kit_gpui::table::{
    Cell, Disclosure, SectionRow, TreeRow, note_row, section_row, tree_row_tinted,
};
use ui_kit_gpui::theme::palette;

use super::commits::plural;
use super::load::Slot;
use super::tree::{CHANGES_KEY, CONFLICTS_KEY, Group, Row, status_name};
use super::view::CompareView;

const STATUS_WIDTH: f32 = 36.0;

pub(super) fn status_color(status: char, conflict: bool) -> Rgba {
    let p = palette();
    match (conflict, status) {
        (true, _) => p.danger_text,
        (_, 'A') => p.success,
        (_, 'D') => p.text_dim,
        _ => p.text,
    }
}

fn disclosure(open: bool) -> Disclosure {
    if open {
        Disclosure::Expanded
    } else {
        Disclosure::Collapsed
    }
}

impl CompareView {
    fn file_row(&mut self, i: usize, cx: &mut Context<Self>) -> AnyElement {
        let Some(row) = self.rows.get(i).cloned() else {
            return div().into_any_element();
        };
        let this = cx.entity().downgrade();
        match row {
            Row::Section { group, count, open } => {
                let (name, key, count_color) = match group {
                    Group::Conflicts => ("Would conflict", CONFLICTS_KEY, Some(palette().danger)),
                    Group::Changes => ("Changed files", CHANGES_KEY, None),
                };
                let toggle = move |_: &mut Window, cx: &mut gpui::App| {
                    let _ = this.update(cx, |v, cx| v.toggle(key.to_string(), cx));
                };
                let r = SectionRow {
                    name: name.into(),
                    count: plural(count, "file", "files").into(),
                    count_color,
                    disclosure: disclosure(open),
                    selected: self.tree_cursor == Some(i),
                };
                section_row(("section", i), r, toggle)
                    .on_click(
                        cx.listener(move |v, _, _, cx| v.click_folder(i, key.to_string(), cx)),
                    )
                    .into_any_element()
            }
            Row::Folder {
                key,
                name,
                depth,
                open,
            } => {
                let toggle_key = key.clone();
                let toggle = move |_: &mut Window, cx: &mut gpui::App| {
                    let _ = this.update(cx, |v, cx| v.toggle(toggle_key.clone(), cx));
                };
                let r = TreeRow {
                    name: name.into(),
                    depth,
                    disclosure: disclosure(open),
                    cells: Vec::new(),
                    selected: self.tree_cursor == Some(i),
                    tooltip: SharedString::from(key.trim_end_matches('/').to_string()),
                };
                tree_row_tinted(("folder", i), r, palette().text, toggle)
                    .on_click(cx.listener(move |v, _, _, cx| v.click_folder(i, key.clone(), cx)))
                    .into_any_element()
            }
            Row::File {
                group,
                path,
                name,
                depth,
                status,
                conflict,
            } => {
                let color = status_color(status, conflict);
                let selected = self
                    .selected
                    .as_ref()
                    .is_some_and(|(g, p)| *g == group && *p == path);
                let what = if conflict {
                    format!("{}, would conflict", status_name(status))
                } else {
                    status_name(status).to_string()
                };
                let letter = if conflict {
                    format!("!{status}")
                } else {
                    status.to_string()
                };
                let r = TreeRow {
                    name: name.into(),
                    depth,
                    disclosure: Disclosure::Leaf,
                    cells: vec![Cell {
                        number: letter.into(),
                        unit: SharedString::default(),
                        color,
                        width: STATUS_WIDTH,
                        unit_slot: Some(0.0),
                        tooltip: Some(what.clone().into()),
                    }],
                    selected,
                    tooltip: format!("{path} ({what})").into(),
                };
                tree_row_tinted(("file", i), r, color, |_, _| {})
                    .on_click(cx.listener(move |v, _, _, cx| v.select(group, path.clone(), cx)))
                    .into_any_element()
            }
            Row::Note(text) => note_row(text, 0).into_any_element(),
        }
    }

    pub(super) fn files_area(&mut self, cx: &mut Context<Self>) -> AnyElement {
        if self.inspect.is_some() {
            return self.inspect_area(cx);
        }
        let p = palette();
        let message = match (&self.files, &self.prediction) {
            (Slot::Failed(e), _) => Some(format!("The changed files could not be listed: {e}")),
            (_, Slot::Failed(e)) => Some(format!("Conflicts could not be predicted: {e}")),
            _ => None,
        };
        let rows = list(
            self.file_list.clone(),
            cx.processor(|this: &mut CompareView, i: usize, _: &mut Window, cx| {
                this.file_row(i, cx)
            }),
        )
        .size_full();
        div()
            .relative()
            .size_full()
            .flex()
            .flex_col()
            .min_h_0()
            .bg(p.canvas)
            .children(message.map(|m| div().p(px(8.0)).text_color(p.danger_text).child(m)))
            .child(
                div().relative().flex_1().min_h_0().child(rows).child(
                    div()
                        .absolute()
                        .inset_0()
                        .child(scrollbar("files-bar", self.file_list.clone())),
                ),
            )
            .into_any_element()
    }
}
