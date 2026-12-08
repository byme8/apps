use std::ops::Range;

use gpui::{
    Context, Div, Modifiers, MouseDownEvent, Pixels, Point, ScrollStrategy, Window, div, point,
    prelude::*, px,
};

use crate::diff_view::DiffView;
use crate::diff_view_edit::{DiffViewEvent, Pos};
use crate::diff_view_inline::columns;
use crate::diff_view_model::{DiffMode, Shown, Side};
use crate::diff_view_row::{Cell, Paint, ROW_HEIGHT, TEXT_PAD};
use crate::diff_view_select::{Column, DiffSelection, TextPoint};
use crate::diff_view_wrap::wrap;
use crate::text_field_word::word_at;
use crate::theme::palette;

pub const LINK_THICKNESS: f32 = 1.0;

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Link {
    pub row: u32,
    pub column: Column,
    pub range: Range<usize>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct NavMark {
    pub side: Side,
    pub line: u32,
    pub range: Range<usize>,
}

fn is_word(text: &str) -> bool {
    text.chars().any(|c| c.is_alphanumeric() || c == '_')
}

impl DiffView {
    pub fn nav_mark(&self) -> Option<(Side, u32, Range<usize>)> {
        self.edit
            .landing
            .as_ref()
            .map(|m| (m.side, m.line, m.range.clone()))
    }

    pub fn clear_nav_mark(&mut self, cx: &mut Context<Self>) {
        if self.edit.landing.take().is_some() {
            cx.notify();
        }
    }

    pub(crate) fn landing_range(&self, row: u32, side: Side) -> Option<Range<usize>> {
        let mark = self.edit.landing.as_ref()?;
        let r = self.rows.get(row as usize)?;
        let line = match mark.side {
            Side::Old => r.old,
            Side::New => r.new,
        };
        let same_cell = self.layout() == DiffMode::Unified || side == mark.side;
        (line == Some(mark.line) && same_cell).then(|| mark.range.clone())
    }

    pub fn caret(&self) -> Option<(Side, Pos)> {
        let s = self.select.selection?;
        let row = self.rows.get(s.head.row as usize)?;
        let (side, line) = match s.column {
            Column::Old => (Side::Old, row.old?),
            Column::New => (Side::New, row.new?),
            Column::Unified => match row.new {
                Some(n) => (Side::New, n),
                None => (Side::Old, row.old?),
            },
        };
        let len = self.side_lines(side).get(line as usize)?.len();
        Some((
            side,
            Pos {
                line,
                offset: s.head.offset.min(len),
            },
        ))
    }

    pub fn reveal(&mut self, side: Side, line: u32, offset: usize, cx: &mut Context<Self>) {
        let of_side = |r: &crate::diff_view_model::Row| match side {
            Side::Old => r.old,
            Side::New => r.new,
        };
        let Some(row) = self.rows.iter().position(|r| of_side(r) == Some(line)) else {
            return;
        };
        let text = self.side_lines(side)[line as usize].clone();
        let mut offset = offset.min(text.len());
        while !text.is_char_boundary(offset) {
            offset -= 1;
        }
        if self.hidden(row as u32)
            && let Some(Shown::Fold { start, .. }) =
                self.shown.get(self.to_shown[row] as usize).copied()
        {
            self.expanded.insert(start);
            self.refresh_shown();
        }
        let column = match (self.layout(), side) {
            (DiffMode::Unified, _) => Column::Unified,
            (DiffMode::SideBySide, Side::Old) => Column::Old,
            (DiffMode::SideBySide, Side::New) => Column::New,
        };
        let at = TextPoint {
            row: row as u32,
            offset,
        };
        self.select.selection = Some(DiffSelection {
            column,
            anchor: at,
            head: at,
        });
        self.select.last_column = column;
        self.edit.goal = None;
        let seg = if self.wrap.active() {
            wrap(&text, self.wrap.cols)
                .iter()
                .rposition(|(b, _)| b.start <= offset)
                .unwrap_or(0)
        } else {
            0
        };
        let display = self.wrap.span(self.to_shown[row] as usize).start + seg;
        self.centre(display);
        let word = word_at(&text, offset);
        let on_word = word.start <= offset && offset < word.end && is_word(&text[word.clone()]);
        let range = if on_word { word } else { offset..offset };
        self.edit.landing = Some(NavMark { side, line, range });
        if !self.wrap.active() {
            let x = columns(&text[..offset]) as f32 * self.char_width;
            let left = self.hscroll.x();
            if x < left || x > left + self.text_width - 2.0 * TEXT_PAD {
                self.hscroll.scroll_by(x - self.text_width / 3.0 - left);
            }
        }
        cx.notify();
    }

    fn centre(&mut self, display: usize) {
        let base = self.scroll.0.borrow().base_handle.clone();
        let height = f32::from(base.bounds().size.height);
        if height <= 0.0 {
            return self.scroll.scroll_to_item(display, ScrollStrategy::Center);
        }
        let max = (self.wrap.lines.len() as f32 * ROW_HEIGHT - height).max(0.0);
        let top = ((display as f32 + 0.5) * ROW_HEIGHT - height / 2.0).clamp(0.0, max);
        base.set_offset(point(base.offset().x, px(-top)));
    }

    pub(crate) fn click(
        &mut self,
        at: TextPoint,
        column: Column,
        e: &MouseDownEvent,
        cx: &mut Context<Self>,
    ) {
        let navigate = e.click_count == 1 && e.modifiers.secondary(cx);
        self.edit.landing = None;
        self.press(
            at,
            column,
            e.click_count,
            e.modifiers.shift && !navigate,
            cx,
        );
        if !navigate {
            return;
        }
        self.select.dragging = false;
        if let Some((side, pos)) = self.caret() {
            cx.emit(DiffViewEvent::Navigate { side, pos });
        }
    }

    fn link_at(&self, position: Point<Pixels>) -> Option<Link> {
        let base = self.scroll.0.borrow().base_handle.clone();
        if !base.bounds().contains(&position) {
            return None;
        }
        let y = f32::from(position.y - base.bounds().top() - base.offset().y);
        let (shown, _) = self.wrap.shown_at((y / ROW_HEIGHT).max(0.0) as usize)?;
        let Shown::Row(row) = *self.shown.get(shown)? else {
            return None;
        };
        let column = self.fit_column(self.column_at(position.x));
        let at = self.point_at(position, column).filter(|p| p.row == row)?;
        let line = self.line_at(row, column)?;
        let range = word_at(line, at.offset.min(line.len()));
        let inside = range.start <= at.offset && at.offset < range.end;
        (inside && is_word(&line[range.clone()])).then_some(Link { row, column, range })
    }

    fn update_link(
        &mut self,
        position: Point<Pixels>,
        modifiers: Modifiers,
        cx: &mut Context<Self>,
    ) {
        let link = if modifiers.secondary(cx) && !self.select.dragging {
            self.link_at(position)
        } else {
            None
        };
        if link != self.edit.link {
            self.edit.link = link;
            cx.notify();
        }
    }

    pub(crate) fn linkable(&self, root: Div, cx: &mut Context<Self>) -> Div {
        root.on_mouse_move(cx.listener(|this, e: &gpui::MouseMoveEvent, _, cx| {
            this.update_link(e.position, e.modifiers, cx);
        }))
        .on_modifiers_changed(cx.listener(
            |this, e: &gpui::ModifiersChangedEvent, window: &mut Window, cx| {
                this.update_link(window.mouse_position(), e.modifiers, cx);
            },
        ))
    }

    pub(crate) fn link_range(&self, row: u32, side: Side) -> Option<Range<usize>> {
        let link = self.edit.link.as_ref().filter(|l| l.row == row)?;
        let matches = match link.column {
            Column::Unified => true,
            Column::Old => side == Side::Old,
            Column::New => side == Side::New,
        };
        matches.then(|| link.range.clone())
    }
}

pub(crate) fn link_underline(cell: &Cell, paint: Paint) -> Option<Div> {
    let range = cell.link.clone()?;
    let cw = paint.char_width.max(1.0);
    let (from, to) = (
        columns(&cell.text[..range.start]),
        columns(&cell.text[..range.end]),
    );
    let (left, right) = match &cell.part {
        Some((bytes, start)) => {
            let (a, b) = (range.start.max(bytes.start), range.end.min(bytes.end));
            if a >= b {
                return None;
            }
            let (a, b) = (columns(&cell.text[..a]), columns(&cell.text[..b]));
            (
                TEXT_PAD + (a - start) as f32 * cw,
                TEXT_PAD + (b - start) as f32 * cw,
            )
        }
        None => (
            TEXT_PAD - paint.scroll_x + from as f32 * cw,
            TEXT_PAD - paint.scroll_x + to as f32 * cw,
        ),
    };
    Some(
        div()
            .absolute()
            .bottom(px(2.0))
            .left(px(left))
            .w(px(right - left))
            .h(px(LINK_THICKNESS))
            .bg(palette().accent),
    )
}
