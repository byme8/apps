use gpui::{
    Bounds, Context, DispatchPhase, Div, MouseButton, MouseDownEvent, MouseMoveEvent, MouseUpEvent,
    Pixels, Point, Window, canvas, point, prelude::*, px,
};

use crate::diff_view::DiffView;
use crate::diff_view_inline::TAB_WIDTH;
use crate::diff_view_model::{DiffMode, Shown};
use crate::diff_view_row::{DIVIDER, MARKER_WIDTH, ROW_HEIGHT, TEXT_PAD};
use crate::diff_view_select::{Column, DIFF_CONTEXT, TextPoint};

const EDIT_CONTEXTS: &str = "KitDiffView KitDiffEdit";

pub(crate) fn offset_for_column(line: &str, target: usize) -> usize {
    let mut col = 0;
    for (i, c) in line.char_indices() {
        let w = if c == '\t' {
            TAB_WIDTH - col % TAB_WIDTH
        } else {
            1
        };
        if target < col + w.div_ceil(2) {
            return i;
        }
        col += w;
    }
    line.len()
}

fn column_of(line: &str, offset: usize) -> usize {
    let head = line.get(..offset).unwrap_or(line);
    head.chars().fold(0, |col, c| {
        col + if c == '\t' {
            TAB_WIDTH - col % TAB_WIDTH
        } else {
            1
        }
    })
}

impl DiffView {
    pub(crate) fn column_at(&self, x: Pixels) -> Column {
        let bounds = self.scroll.0.borrow().base_handle.bounds();
        match self.layout() {
            DiffMode::Unified => Column::Unified,
            DiffMode::SideBySide if x < bounds.left() + (bounds.size.width - px(DIVIDER)) / 2.0 => {
                Column::Old
            }
            DiffMode::SideBySide => Column::New,
        }
    }

    pub(crate) fn point_at(&self, position: Point<Pixels>, column: Column) -> Option<TextPoint> {
        let base = self.scroll.0.borrow().base_handle.clone();
        let bounds = base.bounds();
        if self.shown.is_empty() {
            return None;
        }
        let y = f32::from(position.y - bounds.top() - base.offset().y);
        let above = y < 0.0;
        let last = self.wrap.lines.len().checked_sub(1)?;
        let (ix, seg) = self
            .wrap
            .shown_at(((y / ROW_HEIGHT).max(0.0) as usize).min(last))?;
        let row = |ix: usize| match self.shown[ix] {
            Shown::Row(r) => Some(r),
            Shown::Fold { .. } => None,
        };
        let (r, seg) = match row(ix) {
            Some(r) => (r, seg),
            None => ((ix + 1..self.shown.len()).find_map(row)?, 0),
        };
        let line = self.line_at(r, column).unwrap_or("");
        let part = self.segment(line, seg);
        let half = (f32::from(bounds.size.width) - DIVIDER) / 2.0;
        let gutter = self.select.gutter;
        let left = match column {
            Column::Old => gutter + MARKER_WIDTH,
            Column::New => half + DIVIDER + gutter + MARKER_WIDTH,
            Column::Unified => self.unified_gutters() * gutter + MARKER_WIDTH,
        };
        let x = f32::from(position.x - bounds.left()) - left - TEXT_PAD + self.hscroll.x();
        let col = (x / self.char_width.max(1.0)).round().max(0.0) as usize;
        let offset = match part {
            _ if above => 0,
            Some((bytes, start)) => {
                offset_for_column(line, start + col).clamp(bytes.start, bytes.end)
            }
            None => offset_for_column(line, col),
        };
        Some(TextPoint { row: r, offset })
    }

    pub(crate) fn text_area(&self, column: Column, view: Bounds<Pixels>) -> (Pixels, Pixels) {
        let half = (view.size.width - px(DIVIDER)) / 2.0;
        let gutter = px(self.select.gutter + MARKER_WIDTH);
        match column {
            Column::Old => (view.left() + gutter, view.left() + half),
            Column::New => (view.left() + half + px(DIVIDER) + gutter, view.right()),
            Column::Unified => (
                view.left() + px(self.select.gutter * (self.unified_gutters() - 1.0)) + gutter,
                view.right(),
            ),
        }
    }

    pub fn selection_bounds(&self) -> Option<Bounds<Pixels>> {
        let s = self.select.selection.filter(|s| !s.is_empty())?;
        let (from, to) = s.ordered();
        let last = if to.offset == 0 && to.row > from.row {
            to.row - 1
        } else {
            to.row
        };
        let base = self.scroll.0.borrow().base_handle.clone();
        let view = base.bounds();
        let scrolled = -f32::from(base.offset().y);
        let first_ix = (scrolled / ROW_HEIGHT).max(0.0) as usize;
        let end_ix = (((scrolled + f32::from(view.size.height)) / ROW_HEIGHT)
            .ceil()
            .max(0.0) as usize)
            .min(self.wrap.lines.len());
        let (area_left, area_right) = self.text_area(s.column, view);
        let text_x = |col: usize| {
            let x = area_left + px(TEXT_PAD - self.hscroll.x() + col as f32 * self.char_width);
            x.clamp(area_left, area_right)
        };
        let mut ixs: Option<(usize, usize)> = None;
        let mut xs: Option<(Pixels, Pixels)> = None;
        for ix in first_ix..end_ix {
            let Some((shown, seg)) = self.wrap.shown_at(ix) else {
                continue;
            };
            let Shown::Row(r) = self.shown[shown] else {
                continue;
            };
            if r < from.row || r > last {
                continue;
            }
            ixs = Some((ixs.map_or(ix, |(first, _)| first), ix));
            let Some(line) = self.line_at(r, s.column) else {
                continue;
            };
            let start = if r == from.row {
                column_of(line, from.offset)
            } else {
                0
            };
            let end = column_of(line, if r == to.row { to.offset } else { line.len() });
            let (lo, hi) = match self.segment(line, seg) {
                Some((bytes, col)) => (col, column_of(line, bytes.end)),
                None => (0, usize::MAX),
            };
            let (start, end) = (start.clamp(lo, hi) - lo, end.clamp(lo, hi) - lo);
            let (left, right) = (text_x(start), text_x(end.max(start)));
            xs = Some(xs.map_or((left, right), |(l, r)| (l.min(left), r.max(right))));
        }
        let (first, last) = ixs?;
        let (left, right) = xs.unwrap_or((area_left, area_left));
        let row_y = |ix: usize| {
            (view.top() + base.offset().y + px(ix as f32 * ROW_HEIGHT))
                .clamp(view.top(), view.bottom())
        };
        Some(Bounds::from_corners(
            point(left, row_y(first)),
            point(right, row_y(last + 1)),
        ))
    }

    pub fn scroll_selection_into_view(&mut self, cx: &mut Context<Self>) {
        let Some(s) = self.select.selection.filter(|s| !s.is_empty()) else {
            return;
        };
        let (from, to) = s.ordered();
        let last = if to.offset == 0 && to.row > from.row {
            to.row - 1
        } else {
            to.row
        };
        let mut rows = self
            .shown
            .iter()
            .enumerate()
            .filter_map(|(ix, shown)| match shown {
                Shown::Row(r) if (from.row..=last).contains(r) => Some(ix),
                _ => None,
            });
        let Some(first) = rows.next() else { return };
        let end = self.wrap.span(rows.next_back().unwrap_or(first)).end;
        let first = self.wrap.span(first).start;
        let base = self.scroll.0.borrow().base_handle.clone();
        let height = f32::from(base.bounds().size.height);
        let scrolled = -f32::from(base.offset().y);
        let (top, bottom) = (first as f32 * ROW_HEIGHT, end as f32 * ROW_HEIGHT);
        let target = if top < scrolled || bottom - top > height {
            top
        } else if bottom > scrolled + height {
            bottom - height
        } else {
            return;
        };
        let max = f32::from(base.max_offset().y);
        base.set_offset(point(base.offset().x, px(-target.clamp(0.0, max))));
        cx.notify();
    }

    pub fn selection_contains(&self, position: Point<Pixels>) -> bool {
        let Some(s) = self.select.selection.filter(|s| !s.is_empty()) else {
            return false;
        };
        let base = self.scroll.0.borrow().base_handle.clone();
        if !base.bounds().contains(&position)
            || self.fit_column(self.column_at(position.x)) != s.column
        {
            return false;
        }
        let (from, to) = s.ordered();
        self.point_at(position, s.column)
            .is_some_and(|p| from <= p && p <= to)
    }

    fn select_down(&mut self, e: &MouseDownEvent, window: &mut Window, cx: &mut Context<Self>) {
        window.focus(&self.select.focus, cx);
        self.select.released = None;
        let base = self.scroll.0.borrow().base_handle.clone();
        if !base.bounds().contains(&e.position) {
            return;
        }
        let y = f32::from(e.position.y - base.bounds().top() - base.offset().y);
        let shown = self
            .wrap
            .shown_at((y / ROW_HEIGHT).max(0.0) as usize)
            .map(|(s, _)| s);
        if let Some(Shown::Fold { .. }) = shown.and_then(|s| self.shown.get(s)) {
            return;
        }
        let column = self.column_at(e.position.x);
        if let Some(at) = self.point_at(e.position, column) {
            self.click(at, column, e, cx);
            if !self.select.dragging {
                self.select.released = Some(e.position);
            }
        }
    }

    fn select_drag(&mut self, position: Point<Pixels>, cx: &mut Context<Self>) {
        let Some(selection) = self.select.selection else {
            return;
        };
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
        let inside = point(
            position.x,
            position.y.clamp(bounds.top(), bounds.bottom() - px(1.0)),
        );
        if let Some(head) = self.point_at(inside, selection.column) {
            self.select.selection =
                Some(crate::diff_view_select::DiffSelection { head, ..selection });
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
                        moved
                            .update(cx, |this, cx| this.select_drag(e.position, cx))
                            .ok();
                    }
                });
                let released = view.clone();
                window.on_mouse_event(move |e: &MouseUpEvent, phase, _, cx| {
                    if phase == DispatchPhase::Bubble && e.button == MouseButton::Left {
                        released
                            .update(cx, |this, cx| {
                                let bounds = this.scroll.0.borrow().base_handle.bounds();
                                this.select.dragging = false;
                                this.select.released =
                                    Some(e.position.clamp(&bounds.origin, &bounds.bottom_right()));
                                cx.notify();
                            })
                            .ok();
                    }
                });
            },
        )
        .absolute()
        .size_0();
        let root = if self.edit.on {
            let root = root
                .key_context(EDIT_CONTEXTS)
                .child(self.input_tracker(cx));
            self.edit_actions(root, cx)
        } else {
            root.key_context(DIFF_CONTEXT)
        };
        self.linkable(root, cx)
            .track_focus(&self.select.focus)
            .on_action(cx.listener(Self::copy_selection))
            .on_action(cx.listener(Self::on_select_side))
            .on_action(cx.listener(Self::on_clear))
            .on_mouse_down(MouseButton::Left, cx.listener(Self::select_down))
            .child(tracker)
    }
}
