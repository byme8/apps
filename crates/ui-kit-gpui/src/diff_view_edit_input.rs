use std::ops::Range;

use gpui::{
    Bounds, Context, ElementInputHandler, EntityInputHandler, Pixels, Point, UTF16Selection,
    Window, canvas, point, prelude::*, px, size,
};

use crate::diff_view::DiffView;
use crate::diff_view_edit::Pos;
use crate::diff_view_inline::columns;
use crate::diff_view_row::{ROW_HEIGHT, TEXT_PAD};
use crate::diff_view_wrap::wrap;

fn to_utf16(line: &str, offset: usize) -> usize {
    line[..offset.min(line.len())].encode_utf16().count()
}

fn from_utf16(line: &str, units: usize) -> usize {
    let mut count = 0;
    for (i, c) in line.char_indices() {
        if count >= units {
            return i;
        }
        count += c.len_utf16();
    }
    line.len()
}

impl DiffView {
    fn caret_line(&self) -> Option<(Pos, Pos, u32)> {
        let (anchor, head) = self.cursor()?;
        Some((anchor, head, head.line))
    }

    fn line_range(&self, line: u32, units: &Range<usize>) -> (Pos, Pos) {
        let text = &self.new[line as usize];
        let at = |u| Pos {
            line,
            offset: from_utf16(text, u),
        };
        (at(units.start), at(units.end))
    }

    pub(crate) fn caret_rect(&self) -> Option<Bounds<Pixels>> {
        let (_, head) = self.cursor()?;
        let row = self.edit.new_rows.get(head.line as usize).copied()? as usize;
        let shown = *self.to_shown.get(row)? as usize;
        let line = &self.new[head.line as usize];
        let (seg, start_col) = if self.wrap.active() {
            let parts = wrap(line, self.wrap.cols);
            let i = parts
                .iter()
                .rposition(|(b, _)| b.start <= head.offset)
                .unwrap_or(0);
            (i, parts[i].1)
        } else {
            (0, 0)
        };
        let base = self.scroll.0.borrow().base_handle.clone();
        let view = base.bounds();
        let (left, _) = self.text_area(self.edit_column(), view);
        let col = columns(&line[..head.offset]) - start_col;
        let x = left + px(TEXT_PAD - self.hscroll.x() + col as f32 * self.char_width);
        let y = view.top()
            + base.offset().y
            + px((self.wrap.span(shown).start + seg) as f32 * ROW_HEIGHT);
        Some(Bounds::new(point(x, y), size(px(2.0), px(ROW_HEIGHT))))
    }

    pub(crate) fn input_tracker(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let view = cx.entity();
        let focus = self.select.focus.clone();
        canvas(
            |_, _, _| (),
            move |bounds, (), window, cx| {
                window.handle_input(&focus, ElementInputHandler::new(bounds, view.clone()), cx);
            },
        )
        .absolute()
        .size_full()
    }
}

impl EntityInputHandler for DiffView {
    fn text_for_range(
        &mut self,
        range: Range<usize>,
        actual: &mut Option<Range<usize>>,
        _: &mut Window,
        _: &mut Context<Self>,
    ) -> Option<String> {
        let (_, _, line) = self.caret_line()?;
        let (a, b) = self.line_range(line, &range);
        let text = &self.new[line as usize];
        actual.replace(to_utf16(text, a.offset)..to_utf16(text, b.offset));
        Some(text[a.offset..b.offset].to_owned())
    }

    fn selected_text_range(
        &mut self,
        _: bool,
        _: &mut Window,
        _: &mut Context<Self>,
    ) -> Option<UTF16Selection> {
        let (anchor, head, line) = self.caret_line()?;
        let text = &self.new[line as usize];
        let (from, to) = if anchor.line == head.line {
            (anchor.min(head), anchor.max(head))
        } else {
            (head, head)
        };
        Some(UTF16Selection {
            range: to_utf16(text, from.offset)..to_utf16(text, to.offset),
            reversed: anchor.line == head.line && head < anchor,
        })
    }

    fn set_selected_text_range(
        &mut self,
        range: Range<usize>,
        _: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if let Some((_, _, line)) = self.caret_line() {
            let (a, b) = self.line_range(line, &range);
            self.set_cursor(a, b);
            cx.notify();
        }
    }

    fn text_length_utf16(&mut self, _: &mut Window, _: &mut Context<Self>) -> Option<usize> {
        let (_, _, line) = self.caret_line()?;
        Some(self.new[line as usize].encode_utf16().count())
    }

    fn marked_text_range(&self, _: &mut Window, _: &mut Context<Self>) -> Option<Range<usize>> {
        let (line, range) = self.edit.marked.clone()?;
        let text = self.new.get(line as usize)?;
        Some(to_utf16(text, range.start)..to_utf16(text, range.end))
    }

    fn unmark_text(&mut self, _: &mut Window, cx: &mut Context<Self>) {
        self.edit.marked = None;
        cx.notify();
    }

    fn replace_text_in_range(
        &mut self,
        range: Option<Range<usize>>,
        text: &str,
        _: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let Some((anchor, head, line)) = self.caret_line() else {
            return;
        };
        let marked = self.edit.marked.take().filter(|(l, _)| *l == line);
        let target = match (range, marked) {
            (Some(units), _) => self.line_range(line, &units),
            (None, Some((l, r))) => (
                Pos {
                    line: l,
                    offset: r.start,
                },
                Pos {
                    line: l,
                    offset: r.end,
                },
            ),
            (None, None) => (anchor, head),
        };
        let typing = target.0 == target.1 && text.chars().count() == 1;
        self.replace(target, text, typing, cx);
    }

    fn replace_and_mark_text_in_range(
        &mut self,
        range: Option<Range<usize>>,
        text: &str,
        selected: Option<Range<usize>>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let Some((anchor, head, line)) = self.caret_line() else {
            return;
        };
        let marked = self.edit.marked.clone().filter(|(l, _)| *l == line);
        let target = match (&range, marked) {
            (Some(units), _) => self.line_range(line, units),
            (None, Some((l, r))) => (
                Pos {
                    line: l,
                    offset: r.start,
                },
                Pos {
                    line: l,
                    offset: r.end,
                },
            ),
            (None, None) => (anchor, head),
        };
        let start = target.0.min(target.1);
        self.replace_text_in_range(range, text, window, cx);
        if text.contains('\n') || text.is_empty() {
            return;
        }
        self.edit.marked = Some((start.line, start.offset..start.offset + text.len()));
        if let Some(sel) = selected {
            let units = to_utf16(&self.new[start.line as usize], start.offset);
            let (a, b) = self.line_range(start.line, &(units + sel.start..units + sel.end));
            self.set_cursor(a, b);
        }
        cx.notify();
    }

    fn bounds_for_range(
        &mut self,
        _: Range<usize>,
        _: Bounds<Pixels>,
        _: &mut Window,
        _: &mut Context<Self>,
    ) -> Option<Bounds<Pixels>> {
        self.caret_rect()
    }

    fn character_index_for_point(
        &mut self,
        _: Point<Pixels>,
        _: &mut Window,
        _: &mut Context<Self>,
    ) -> Option<usize> {
        None
    }
}
