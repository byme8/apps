use gpui::{AnyElement, ClickEvent, Context, Div, Stateful, Window, div, prelude::*, px};
use ui_kit_gpui::columns::ROW_HEIGHT;
use ui_kit_gpui::selection::Highlight;
use ui_kit_gpui::status_cell::{FileStatus, StatusCell};
use ui_kit_gpui::table::{CELL_PAD_X, Disclosure, RowExtras, RowMark, TreeRow, tree_row_tagged};
use ui_kit_gpui::theme::{palette, space, text};

use super::format;
use super::history_menu::on_history_press;
use super::history_rows::{HistoryRow, RowKey};
use super::path_tree::leaf_name;
use super::row_look;
use super::shell::Shell;
use crate::git::history::{Change, Kind};

const NAME_MIN_WIDTH: f32 = 96.0;

fn status(change: Change) -> FileStatus {
    match change {
        Change::Added => FileStatus::Added,
        Change::Modified => FileStatus::Modified,
        Change::Deleted => FileStatus::Deleted,
    }
}

fn line(name: String, disclosure: Disclosure, tooltip: String) -> TreeRow {
    TreeRow {
        name: name.into(),
        depth: 0,
        disclosure,
        cells: Vec::new(),
        selected: false,
        tooltip: tooltip.into(),
        name_min_width: NAME_MIN_WIDTH,
    }
}

impl Shell {
    pub fn history_row(&mut self, i: usize, window: &Window, cx: &mut Context<Self>) -> AnyElement {
        let Some(row) = self.history.rows.get(i).cloned() else {
            return div().into_any_element();
        };
        let key = row.key();
        let selected = self.history.sel.as_ref() == Some(&key);
        let focused = self.history.focus.is_focused(window);
        let mark = row_look::mark(selected, focused);
        match row {
            HistoryRow::Day(day) => div()
                .h(px(ROW_HEIGHT))
                .flex()
                .items_center()
                .px(px(space::ROW_INSET_X + CELL_PAD_X))
                .text_size(px(text::SMALL))
                .text_color(palette().text_dim)
                .child(day)
                .into_any_element(),
            HistoryRow::File { step, path, change } => {
                let name = leaf_name(&path).to_string();
                let cell = StatusCell::new(status(change), name).strong(selected);
                let (label, tip) = (path.clone().into(), path.clone().into());
                let row = row_look::status_tree_row(
                    ("step-file", i),
                    1,
                    cell,
                    label,
                    selected,
                    focused,
                    tip,
                );
                self.step_file_row(row, step, path, cx)
            }
            HistoryRow::Version {
                step,
                time,
                title,
                path,
                change,
            } => {
                let name = format!("{time}  {title}");
                let cell = StatusCell::new(status(change), name.clone()).strong(selected);
                let tip = format!("{name}. {path}").into();
                let row = row_look::status_tree_row(
                    ("step-file", i),
                    0,
                    cell,
                    name.into(),
                    selected,
                    focused,
                    tip,
                );
                self.step_file_row(row, step, path, cx)
            }
            HistoryRow::Step {
                id,
                time,
                title,
                kind,
                files,
                open,
            } => {
                let color = match kind {
                    Kind::Edit | Kind::Away | Kind::Restore => palette().text,
                    Kind::Git => palette().accent,
                };
                let hint = match files {
                    0 => format!("{time}  {title}. No file changed."),
                    n => format!("{time}  {title}. {}.", format::files(n)),
                };
                let disclosure = match (files, open) {
                    (0, _) => Disclosure::Leaf,
                    (_, true) => Disclosure::Expanded,
                    (_, false) => Disclosure::Collapsed,
                };
                let name = format!("{time}  {title}");
                let row = line(name, disclosure, hint);
                let row = self.step_row(i, id, row, files, mark, color, cx);
                on_history_press(row, key.clone(), cx)
                    .on_click(cx.listener(move |s, _: &ClickEvent, window, cx| {
                        window.focus(&s.history.focus, cx);
                        s.select_history(key.clone(), cx);
                        s.open_history_row(None, cx);
                    }))
                    .into_any_element()
            }
            HistoryRow::Start(time) => {
                let name = format!("{time}  Start of history");
                let tip = "The files as they were when recording began".to_string();
                let row = line(name, Disclosure::Leaf, tip);
                let row = self.step_row(i, 0, row, 0, mark, palette().text_dim, cx);
                on_history_press(row, RowKey::Start, cx)
                    .on_click(cx.listener(|s, _: &ClickEvent, window, cx| {
                        window.focus(&s.history.focus, cx);
                        s.select_history(RowKey::Start, cx);
                    }))
                    .into_any_element()
            }
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn step_row(
        &self,
        i: usize,
        id: u64,
        row: TreeRow,
        files: usize,
        mark: RowMark,
        color: gpui::Rgba,
        cx: &mut Context<Self>,
    ) -> Stateful<Div> {
        let count = (files > 0).then(|| {
            div()
                .flex_none()
                .pr(px(CELL_PAD_X))
                .text_color(palette().text_dim)
                .child(format::count(files))
                .into_any_element()
        });
        let this = cx.entity().downgrade();
        let toggle = move |_: &mut Window, cx: &mut gpui::App| {
            let _ = this.update(cx, |s, cx| {
                s.set_step_open(id, !s.history.open.contains(&id), cx)
            });
        };
        let extras = RowExtras {
            tag: None,
            trail: count,
        };
        tree_row_tagged(
            ("step", i),
            row,
            extras,
            mark,
            color,
            Highlight::default(),
            toggle,
        )
    }

    fn step_file_row(
        &self,
        row: Stateful<Div>,
        step: u64,
        path: String,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let key = RowKey::File(step, path.clone());
        let pressed = key.clone();
        let row = row.on_click(cx.listener(move |s, ev: &ClickEvent, window, cx| {
            window.focus(&s.history.focus, cx);
            s.select_history(key.clone(), cx);
            if ev.click_count() == 2 {
                s.keep_step_file(step, &path, cx);
            }
        }));
        on_history_press(row, pressed, cx).into_any_element()
    }
}
