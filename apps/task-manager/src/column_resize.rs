use chrono::{DateTime, Local};
use gpui::{
    App, Context, Div, DragMoveEvent, Pixels, ScrollHandle, Stateful, Window, div, prelude::*, px,
};
use ui_kit_gpui::table::{
    ColumnResize, NAME_MIN_WIDTH, ResizeStart, dragged_width, fit_width, min_width, resize_grip,
};
use ui_kit_gpui::theme::space;

use crate::cells::{self, unit_slot};
use crate::format::{self, Value};
use crate::model::Row;
use crate::sample::Process;
use crate::shell::Shell;
use crate::tree::Column;

const MAX_COLUMN_WIDTH: f32 = 600.0;

#[derive(Default)]
pub struct ColumnView {
    shown: Vec<Option<f32>>,
    drag: Option<(Column, ResizeStart)>,
    pub scroll_x: ScrollHandle,
}

pub fn value(column: Column, p: &Process, now: DateTime<Local>) -> Value {
    match column {
        Column::Pid => format::pid(p.id.pid),
        Column::Started => format::started(format::local_time(p.id.start), now),
        Column::Cpu | Column::Name => format::cpu(p.cpu),
        Column::Memory => format::memory(p.memory),
        Column::Disk => format::disk(p.disk),
        Column::Gpu => format::cpu(p.gpu),
        Column::GpuMemory => format::gpu_memory(p.gpu_memory),
        Column::Network => format::network(p.network),
    }
}

impl Shell {
    pub fn column_width(&self, column: Column) -> Option<f32> {
        self.columns.shown.get(column as usize).copied().flatten()
    }

    pub fn update_shown_widths(&mut self, window: &mut Window, cx: &App) {
        self.columns.shown = Column::ALL
            .iter()
            .map(|&column| {
                let width = self.settings.widths.width(column)?;
                Some(width.max(min_width(window, cx, column.label(), unit_slot(column))))
            })
            .collect();
    }

    pub fn table_min_width(&self) -> f32 {
        let fixed: f32 = self.columns.shown.iter().flatten().sum();
        2.0 * space::ROW_INSET_X + NAME_MIN_WIDTH + fixed
    }

    pub fn resize_grips(&self, cx: &mut Context<Self>) -> Div {
        let this = cx.entity().downgrade();
        let slots = Column::ALL[1..].iter().map(|&column| {
            let (start, fit, end) = (this.clone(), this.clone(), this.clone());
            let grip: Stateful<Div> = resize_grip(
                ("resize", column as usize),
                column as usize,
                move |x: Pixels, cx: &mut App| {
                    let _ = start.update(cx, |shell, _| {
                        shell.columns.drag = shell
                            .column_width(column)
                            .map(|width| (column, ResizeStart { x, width }));
                    });
                },
                move |window, cx| {
                    let _ = fit.update(cx, |shell, cx| shell.fit_column(column, window, cx));
                },
                move |cx: &mut App| {
                    let _ = end.update(cx, |shell, _| {
                        shell.columns.drag = None;
                        shell.save();
                    });
                },
            );
            div()
                .relative()
                .flex_none()
                .h_full()
                .w(px(self.column_width(column).unwrap_or_default()))
                .child(grip)
        });
        div()
            .absolute()
            .inset_0()
            .px(px(space::ROW_INSET_X))
            .flex()
            .child(div().flex_1().min_w(px(NAME_MIN_WIDTH)))
            .children(slots)
    }

    pub fn on_resize_drag(
        &mut self,
        e: &DragMoveEvent<ColumnResize>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let index = e.drag(cx).column;
        let Some((column, start)) = self.columns.drag.filter(|(c, _)| *c as usize == index) else {
            return;
        };
        let min = min_width(window, cx, column.label(), unit_slot(column));
        let max = MAX_COLUMN_WIDTH.max(start.width);
        let width = dragged_width(start, e.event.position.x, min, max, window, cx);
        if self.column_width(column) != Some(width) {
            let visible = f32::from(self.columns.scroll_x.bounds().size.width);
            let before = self.table_min_width().max(visible);
            self.settings.widths.set(column, width);
            self.update_shown_widths(window, cx);
            let grown = self.table_min_width().max(visible) - before;
            let mut offset = self.columns.scroll_x.offset();
            offset.x = (offset.x - px(grown)).min(px(0.));
            self.columns.scroll_x.set_offset(offset);
            cx.notify();
        }
    }

    fn fit_column(&mut self, column: Column, window: &mut Window, cx: &mut Context<Self>) {
        if self.column_width(column).is_none() {
            return;
        }
        let now = Local::now();
        let first = self.list.logical_scroll_top().item_ix;
        let height = f32::from(self.list.viewport_bounds().size.height);
        let shown = (height / ui_kit_gpui::columns::ROW_HEIGHT).ceil() as usize + 1;
        let numbers: Vec<_> = self.model.rows[first.min(self.model.rows.len())..]
            .iter()
            .take(shown)
            .filter_map(|row| match row {
                Row::Process { row, .. } => {
                    Some(value(column, &self.model.tree.nodes[row.node], now).number)
                }
                _ => None,
            })
            .collect();
        let total = cells::total(column, &self.model);
        let fit = fit_width(
            window,
            cx,
            column.label(),
            unit_slot(column),
            &total,
            numbers.iter().map(|n| n.as_ref()),
        );
        self.settings.widths.set(column, fit.round());
        self.update_shown_widths(window, cx);
        self.save();
        cx.notify();
    }
}
