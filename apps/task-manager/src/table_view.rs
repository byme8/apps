use chrono::Local;
use gpui::{
    AnyElement, ClickEvent, Context, IntoElement, MouseButton, MouseDownEvent, Window, div, list,
    prelude::*, px,
};
use ui_kit_gpui::columns::HEADER_HEIGHT;
use ui_kit_gpui::inspect::InspectExt;
use ui_kit_gpui::scrollbar::{TRACK_WIDTH, scrollbar};
use ui_kit_gpui::selection::Gesture;
use ui_kit_gpui::table::{
    Cell, HeaderCell, SectionRow, TreeRow, header_cell, header_row, note_row, section_row_marked,
    tree_row_marked,
};
use ui_kit_gpui::theme::palette;
use ui_kit_gpui::widgets::tip;

use crate::cells::{self, cell, unit_slot};
use crate::column_resize::value;
use crate::format;
use crate::list_sync;
use crate::model::Row;
use crate::shell::Shell;
use crate::tree::Column;

const NO_GROUPS: &str = "Pin processes you want to keep together. Press Ctrl+N, or right-click a process and choose Pin as group.";
const NO_MATCHES: &str = "No matching processes.";
const NO_FILTER_MATCHES: &str = "No processes match the filter.";

impl Shell {
    pub fn table(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        self.sync_list();
        self.update_shown_widths(window, cx);
        let sort = self.model.sort;
        let header = header_row()
            .relative()
            .children(Column::ALL.into_iter().map(|column| {
                let total = cells::total(column, &self.model);
                let unavailable = self.unavailable(column);
                let active = sort.column == column;
                let direction = match (column, sort.descending) {
                    (Column::Name, false) => "A to Z",
                    (Column::Name, true) => "Z to A",
                    (Column::Started, false) => "oldest first",
                    (Column::Started, true) => "newest first",
                    (_, false) => "ascending",
                    (_, true) => "descending",
                };
                let accessible = if active {
                    format!("{}, sorted {direction}", column.label())
                } else {
                    format!("{}, not sorted", column.label())
                };
                header_cell(
                    ("header", column as usize),
                    HeaderCell {
                        label: column.label().into(),
                        arrow: active.then_some(if sort.descending { "↓" } else { "↑" }),
                        total,
                        width: self.column_width(column),
                        unit_slot: unit_slot(column),
                        accessible: accessible.into(),
                    },
                )
                .debug_selector(move || format!("sort {}", column.key()))
                .when_some(unavailable, |cell, why| cell.tooltip(tip(why)))
                .on_click(
                    cx.listener(move |shell, _: &ClickEvent, _, cx| shell.click_sort(column, cx)),
                )
            }));
        let header = header
            .overflow_hidden()
            .child(self.resize_grips(cx))
            .on_drag_move(cx.listener(Self::on_resize_drag));
        let rows = list(
            self.list.clone(),
            cx.processor(|shell: &mut Shell, i: usize, _, cx| shell.row(i, cx)),
        )
        .flex_1()
        .min_h_0();
        let min_width = self.table_min_width();
        let x_overflow = px(min_width) > self.columns.scroll_x.bounds().size.width;
        let content = div()
            .flex()
            .flex_col()
            .flex_1()
            .min_h_0()
            .w_full()
            .min_w(px(min_width))
            .child(header)
            .child(rows)
            .child(list_sync::height_keeper(cx, min_width, x_overflow));
        let scroller = div()
            .id("table-x")
            .flex()
            .flex_col()
            .flex_1()
            .min_h_0()
            .overflow_x_scroll()
            .restrict_scroll_to_axis()
            .track_scroll(&self.columns.scroll_x)
            .child(content);
        let rows_bar = div()
            .absolute()
            .top(px(HEADER_HEIGHT))
            .left_0()
            .right_0()
            .bottom(px(if x_overflow { TRACK_WIDTH } else { 0. }))
            .child(scrollbar("rows-bar", self.list.clone()));
        div()
            .relative()
            .flex()
            .flex_col()
            .flex_1()
            .min_w_0()
            .min_h_0()
            .child(scroller)
            .child(rows_bar)
            .child(scrollbar("table-x-bar", self.columns.scroll_x.clone()).horizontal())
            .children(self.menu_anchor(cx))
    }

    fn sync_list(&mut self) {
        if self.list_generation == self.model.generation {
            return;
        }
        self.list_generation = self.model.generation;
        let rows = list_sync::shown(&self.model);
        list_sync::sync(&self.list, &self.list_rows, &rows);
        self.list_rows = rows;
    }

    fn row(&mut self, i: usize, cx: &mut Context<Self>) -> AnyElement {
        let Some(row) = self.model.rows.get(i).copied() else {
            return div().into_any_element();
        };
        let focused = self.model.selected_index() == Some(i);
        let Some(key) = self.model.key_at(i) else {
            return note_row(self.note_text(row), 0).into_any_element();
        };
        let this = cx.entity().downgrade();
        let toggle = move |_: &mut Window, cx: &mut gpui::App| {
            let _ = this.update(cx, |shell, cx| {
                if let Some(i) = shell.model.index_of(key) {
                    shell.toggle_row(i, cx);
                }
            });
        };
        let el = match row {
            Row::Hint | Row::Note => return div().into_any_element(),
            Row::Header {
                section,
                disclosure,
            } => {
                let (name, count, count_color) = self.section_label(section);
                let mark = self.model.mark_if(i, focused);
                let r = SectionRow {
                    name,
                    count,
                    count_color,
                    disclosure,
                    selected: focused,
                };
                section_row_marked(("section", i), r, mark, toggle)
            }
            Row::Process { row: v, dim, .. } => {
                let now = Local::now();
                let p = &self.model.tree.nodes[v.node];
                let started_at = format::local_time(p.id.start);
                let cells = Column::ALL[1..]
                    .iter()
                    .map(|&column| Cell {
                        width: self.column_width(column).unwrap_or_default(),
                        tooltip: (column == Column::Started)
                            .then(|| started_at.map(|at| format::started_tooltip(at, now).into()))
                            .flatten(),
                        ..cell(value(column, p, now), column)
                    })
                    .collect();
                let r = TreeRow {
                    name: p.name.clone(),
                    depth: v.depth,
                    disclosure: v.disclosure,
                    cells,
                    selected: focused,
                    tooltip: format!("{}\nPID {}", p.name, p.id.pid).into(),
                };
                let p = palette();
                let color = if dim { p.text_dim } else { p.text };
                tree_row_marked(("row", i), r, self.model.mark(i), color, toggle)
            }
        };
        let section = matches!(row, Row::Header { .. });
        let el = el.debug_selector(move || key.selector());
        let el = el
            .on_click(cx.listener(move |shell, e: &ClickEvent, window, cx| {
                let Some(i) = shell.model.index_of(key) else {
                    return;
                };
                let gesture = Gesture::from_click(&e.modifiers());
                shell.model.click(i, gesture);
                if gesture == Gesture::Focus && e.click_count() == 2 {
                    shell.toggle_row(i, cx);
                }
                window.focus(&shell.focus, cx);
                cx.notify();
            }))
            .on_mouse_down(
                MouseButton::Right,
                cx.listener(move |shell, e: &MouseDownEvent, window, cx| {
                    if let Some(i) = shell.model.index_of(key) {
                        if shell.multi_selected(key).is_none() {
                            shell.model.select(i);
                        }
                        window.focus(&shell.focus, cx);
                        shell.open_row_menu(key, e.position, window, cx);
                    }
                }),
            );
        if section {
            el.inspect_as("section").into_any_element()
        } else {
            el.into_any_element()
        }
    }

    pub fn toggle_row(&mut self, i: usize, cx: &mut Context<Self>) {
        if self.group_header_locked(i) {
            return;
        }
        if self.model.toggle(i) {
            self.save_groups();
        }
        cx.notify();
    }

    pub fn note_text(&self, row: Row) -> &'static str {
        if matches!(row, Row::Hint) {
            NO_GROUPS
        } else if self.model.filter_active() {
            NO_FILTER_MATCHES
        } else {
            NO_MATCHES
        }
    }

    pub fn reveal_selection(&mut self) {
        self.sync_list();
        if let Some(i) = self.model.selected_index() {
            self.list.scroll_to_reveal_item(i);
        }
    }
}
