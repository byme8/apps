use gpui::{
    Context, DispatchPhase, Div, MouseButton, MouseDownEvent, MouseMoveEvent, MouseUpEvent, Pixels, Point, Window,
    canvas, point, prelude::*, px,
};

use crate::diff_view::DiffView;
use crate::diff_view_inline::TAB_WIDTH;
use crate::diff_view_model::{DiffMode, Shown};
use crate::diff_view_row::{DIVIDER, MARKER_WIDTH, ROW_HEIGHT, TEXT_PAD};
use crate::diff_view_select::{Column, DIFF_CONTEXT, TextPoint};

fn offset_for_column(line: &str, target: usize) -> usize {
    let mut col = 0;
    for (i, c) in line.char_indices() {
        let w = if c == '\t' { TAB_WIDTH - col % TAB_WIDTH } else { 1 };
        if target < col + w.div_ceil(2) {
            return i;
        }
        col += w;
    }
    line.len()
}

impl DiffView {
    fn column_at(&self, x: Pixels) -> Column {
        let bounds = self.scroll.0.borrow().base_handle.bounds();
        match self.layout() {
            DiffMode::Unified => Column::Unified,
            DiffMode::SideBySide if x < bounds.left() + (bounds.size.width - px(DIVIDER)) / 2.0 => Column::Old,
            DiffMode::SideBySide => Column::New,
        }
    }

    fn point_at(&self, position: Point<Pixels>, column: Column) -> Option<TextPoint> {
        let base = self.scroll.0.borrow().base_handle.clone();
        let bounds = base.bounds();
        if self.shown.is_empty() {
            return None;
        }
        let y = f32::from(position.y - bounds.top() - base.offset().y);
        let above = y < 0.0;
        let ix = ((y / ROW_HEIGHT).max(0.0) as usize).min(self.shown.len() - 1);
        let row = |ix: usize| match self.shown[ix] {
            Shown::Row(r) => Some(r),
            Shown::Fold { .. } => None,
        };
        let r = row(ix).or_else(|| (ix + 1..self.shown.len()).find_map(row))?;
        let line = self.line_at(r, column).unwrap_or("");
        let half = (f32::from(bounds.size.width) - DIVIDER) / 2.0;
        let gutter = self.select.gutter;
        let left = match column {
            Column::Old => gutter + MARKER_WIDTH,
            Column::New => half + DIVIDER + gutter + MARKER_WIDTH,
            Column::Unified => 2.0 * gutter + MARKER_WIDTH,
        };
        let x = f32::from(position.x - bounds.left()) - left - TEXT_PAD + self.hscroll.x();
        let col = (x / self.char_width.max(1.0)).round().max(0.0) as usize;
        let offset = if above { 0 } else { offset_for_column(line, col) };
        Some(TextPoint { row: r, offset })
    }

    fn select_down(&mut self, e: &MouseDownEvent, window: &mut Window, cx: &mut Context<Self>) {
        window.focus(&self.select.focus, cx);
        let base = self.scroll.0.borrow().base_handle.clone();
        if !base.bounds().contains(&e.position) {
            return;
        }
        let y = f32::from(e.position.y - base.bounds().top() - base.offset().y);
        if let Some(Shown::Fold { .. }) = self.shown.get((y / ROW_HEIGHT).max(0.0) as usize) {
            return;
        }
        let column = self.column_at(e.position.x);
        if let Some(at) = self.point_at(e.position, column) {
            self.press(at, column, e.click_count, e.modifiers.shift, cx);
        }
    }

    fn select_drag(&mut self, position: Point<Pixels>, cx: &mut Context<Self>) {
        let Some(selection) = self.select.selection else { return };
        let base = self.scroll.0.borrow().base_handle.clone();
        let bounds = base.bounds();
        let over = if position.y < bounds.top() {
            position.y - bounds.top()
        } else if position.y > bounds.bottom() {
            position.y - bounds.bottom()
        } else {
            px(0.0)
        };
        if over != px(0.0) {
            let offset = base.offset();
            let max = base.max_offset().y;
            base.set_offset(point(offset.x, (offset.y - over).clamp(-max, px(0.0))));
        }
        let inside = point(position.x, position.y.clamp(bounds.top(), bounds.bottom() - px(1.0)));
        if let Some(head) = self.point_at(inside, selection.column) {
            self.select.selection = Some(crate::diff_view_select::DiffSelection { head, ..selection });
            cx.notify();
        }
    }

    pub(crate) fn selectable(&self, root: Div, cx: &mut Context<Self>) -> Div {
        let view = cx.entity().downgrade();
        let dragging = self.select.dragging;
        let tracker = canvas(
            |_, _, _| (),
            move |_, (), window, _| {
                if !dragging {
                    return;
                }
                let moved = view.clone();
                window.on_mouse_event(move |e: &MouseMoveEvent, phase, _, cx| {
                    if phase == DispatchPhase::Bubble {
                        moved.update(cx, |this, cx| this.select_drag(e.position, cx)).ok();
                    }
                });
                let released = view.clone();
                window.on_mouse_event(move |e: &MouseUpEvent, phase, _, cx| {
                    if phase == DispatchPhase::Bubble && e.button == MouseButton::Left {
                        released
                            .update(cx, |this, cx| {
                                this.select.dragging = false;
                                cx.notify();
                            })
                            .ok();
                    }
                });
            },
        )
        .absolute()
        .size_0();
        root.key_context(DIFF_CONTEXT)
            .track_focus(&self.select.focus)
            .on_action(cx.listener(Self::copy_selection))
            .on_action(cx.listener(Self::on_select_side))
            .on_action(cx.listener(Self::on_clear))
            .on_mouse_down(MouseButton::Left, cx.listener(Self::select_down))
            .child(tracker)
    }
}
