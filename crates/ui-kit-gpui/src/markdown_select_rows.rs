use std::ops::Range;
use std::sync::Arc;

use gpui::{Bounds, Pixels, TextAlign, TextLayout, WrappedLineLayout, point, px};

pub(crate) struct Row {
    line: Arc<WrappedLineLayout>,
    line_at: usize,
    range: Range<usize>,
    from_x: Pixels,
    left: Pixels,
    width: Pixels,
    top: Pixels,
    height: Pixels,
}

impl Row {
    pub(crate) fn bottom(&self) -> Pixels {
        self.top + self.height
    }

    fn fit(&self, at: usize) -> usize {
        (self.line_at + at).clamp(self.range.start, self.range.end)
    }

    pub(crate) fn caret(&self, x: Pixels) -> usize {
        let x = (x - self.left).max(px(0.0));
        if x >= self.width {
            return self.range.end;
        }
        self.fit(
            self.line
                .unwrapped_layout
                .closest_index_for_x(self.from_x + x),
        )
    }

    pub(crate) fn under(&self, x: Pixels) -> usize {
        let x = (x - self.left).min(self.width - px(0.5)).max(px(0.0));
        let line = &self.line.unwrapped_layout;
        self.fit(line.index_for_x(self.from_x + x).unwrap_or(line.len))
    }

    fn rect(&self, range: &Range<usize>) -> Option<Bounds<Pixels>> {
        let from = range.start.max(self.range.start);
        let to = range.end.min(self.range.end);
        if from >= to {
            return None;
        }
        let x = |at: usize| {
            let along = self.line.unwrapped_layout.x_for_index(at - self.line_at);
            self.left + along - self.from_x
        };
        let right = if to == self.range.end {
            self.left + self.width
        } else {
            x(to)
        };
        Some(Bounds::from_corners(
            point(x(from), self.top),
            point(right, self.bottom()),
        ))
    }
}

pub(crate) fn rows(layout: &TextLayout, align: TextAlign) -> Vec<Row> {
    let bounds = layout.bounds();
    let height = layout.line_height();
    let mut rows = Vec::new();
    let mut top = bounds.top();
    let mut line_at = 0;
    for line in layout.line_layouts() {
        let whole = line.unwrapped_layout.clone();
        let ends = line
            .wrap_boundaries()
            .iter()
            .map(|wrap| {
                let glyph = &whole.runs[wrap.run_ix].glyphs[wrap.glyph_ix];
                (glyph.index, glyph.position.x)
            })
            .chain([(whole.len, whole.width)]);
        let (mut from, mut from_x) = (0, px(0.0));
        for (to, to_x) in ends {
            let width = to_x - from_x;
            let left = match align {
                TextAlign::Left => bounds.left(),
                TextAlign::Center => bounds.left() + (bounds.size.width - width) / 2.0,
                TextAlign::Right => bounds.right() - width,
            };
            rows.push(Row {
                line: line.clone(),
                line_at,
                range: line_at + from..line_at + to,
                from_x,
                left,
                width,
                top,
                height,
            });
            top += height;
            (from, from_x) = (to, to_x);
        }
        line_at += whole.len + 1;
    }
    rows
}

pub(crate) fn rects(
    layout: &TextLayout,
    align: TextAlign,
    range: &Range<usize>,
) -> Vec<Bounds<Pixels>> {
    rows(layout, align)
        .iter()
        .filter_map(|row| row.rect(range))
        .collect()
}
