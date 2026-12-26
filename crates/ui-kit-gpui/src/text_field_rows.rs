use std::ops::Range;

use gpui::{
    Bounds, Pixels, Point, SharedString, TextRun, WindowTextSystem, WrappedLine, point, px, size,
};

#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Row {
    pub start: usize,
    pub end: usize,
    pub line: usize,
    pub x0: Pixels,
    pub last: bool,
}

pub(crate) struct Wrapped {
    pub text: SharedString,
    pub lines: Vec<WrappedLine>,
    pub starts: Vec<usize>,
    pub rows: Vec<Row>,
    pub line_height: Pixels,
    pub font_size: Pixels,
    pub run: TextRun,
    pub wrap_width: Pixels,
}

pub(crate) fn line_start(text: &str, offset: usize) -> usize {
    text[..offset].rfind('\n').map_or(0, |i| i + 1)
}

pub(crate) fn line_end(text: &str, offset: usize) -> usize {
    text[offset..].find('\n').map_or(text.len(), |i| offset + i)
}

pub(crate) fn row_count(lines: &[WrappedLine]) -> usize {
    lines
        .iter()
        .map(|l| l.wrap_boundaries().len() + 1)
        .sum::<usize>()
        .max(1)
}

impl Wrapped {
    pub fn shape(
        system: &WindowTextSystem,
        text: SharedString,
        runs: &[TextRun],
        font_size: Pixels,
        wrap_width: Pixels,
        line_height: Pixels,
    ) -> Self {
        let lines: Vec<WrappedLine> = system
            .shape_text(text.clone(), font_size, runs, Some(wrap_width), None)
            .map(|lines| lines.into_iter().collect())
            .unwrap_or_default();
        let mut starts = Vec::with_capacity(lines.len());
        let mut rows = Vec::new();
        let mut at = 0;
        for (i, line) in lines.iter().enumerate() {
            starts.push(at);
            let layout = &line.unwrapped_layout;
            let mut row_start = 0;
            for b in line.wrap_boundaries() {
                let ix = layout.runs[b.run_ix].glyphs[b.glyph_ix].index;
                rows.push(Row {
                    start: at + row_start,
                    end: at + ix,
                    line: i,
                    x0: layout.x_for_index(row_start),
                    last: false,
                });
                row_start = ix;
            }
            rows.push(Row {
                start: at + row_start,
                end: at + line.len(),
                line: i,
                x0: layout.x_for_index(row_start),
                last: true,
            });
            at += line.len() + 1;
        }
        let run = TextRun {
            len: text.len(),
            underline: None,
            ..runs.first().cloned().unwrap_or_else(empty_run)
        };
        Wrapped {
            text,
            lines,
            starts,
            rows,
            line_height,
            font_size,
            run,
            wrap_width,
        }
    }

    pub fn reshape(&self, system: &WindowTextSystem, text: SharedString) -> Self {
        let run = TextRun {
            len: text.len(),
            ..self.run.clone()
        };
        Self::shape(
            system,
            text,
            &[run],
            self.font_size,
            self.wrap_width,
            self.line_height,
        )
    }

    pub fn height(&self) -> Pixels {
        self.line_height * self.rows.len().max(1) as f32
    }

    pub fn row_of(&self, offset: usize) -> usize {
        self.rows
            .iter()
            .rposition(|r| r.start <= offset)
            .unwrap_or(0)
    }

    fn x_in_row(&self, row: &Row, offset: usize) -> Pixels {
        let layout = &self.lines[row.line].unwrapped_layout;
        layout.x_for_index(offset - self.starts[row.line]) - row.x0
    }

    pub fn row_at(&self, offset: usize, at_row_end: bool) -> usize {
        let r = self.row_of(offset);
        let ends_above = r > 0 && self.rows[r - 1].end == offset && !self.rows[r - 1].last;
        if at_row_end && ends_above { r - 1 } else { r }
    }

    pub fn caret(&self, offset: usize) -> Point<Pixels> {
        self.caret_at(offset, false)
    }

    pub fn caret_at(&self, offset: usize, at_row_end: bool) -> Point<Pixels> {
        let r = self.row_at(offset, at_row_end);
        match self.rows.get(r) {
            Some(row) => point(
                self.x_in_row(row, offset.min(row.end)).min(self.wrap_width),
                self.line_height * r as f32,
            ),
            None => point(px(0.0), px(0.0)),
        }
    }

    pub fn index_in_row(&self, r: usize, x: Pixels) -> usize {
        let Some(row) = self.rows.get(r) else {
            return 0;
        };
        let layout = &self.lines[row.line].unwrapped_layout;
        let start = self.starts[row.line];
        let mut ix =
            (start + layout.closest_index_for_x(x.max(px(0.0)) + row.x0)).clamp(row.start, row.end);
        if !row.last && ix >= row.end && row.end > row.start {
            ix = self.text[..row.end]
                .char_indices()
                .next_back()
                .map_or(row.start, |(i, _)| i)
                .max(row.start);
        }
        ix
    }

    pub fn index_at(&self, position: Point<Pixels>) -> usize {
        let last = self.rows.len().saturating_sub(1) as isize;
        let r = ((position.y / self.line_height).floor() as isize).clamp(0, last) as usize;
        self.index_in_row(r, position.x)
    }

    pub fn vertical(&self, row: usize, delta: isize, goal_x: Pixels) -> Option<usize> {
        let r = row as isize + delta;
        (r >= 0 && (r as usize) < self.rows.len()).then(|| self.index_in_row(r as usize, goal_x))
    }

    pub fn bands(&self, range: &Range<usize>, newline: Pixels) -> Vec<Bounds<Pixels>> {
        let mut out = Vec::new();
        for (r, row) in self.rows.iter().enumerate() {
            let crosses = row.last && range.end > row.end;
            let (s, e) = (range.start.max(row.start), range.end.min(row.end));
            if s > e || (s == e && !crosses) {
                continue;
            }
            let x1 = self.x_in_row(row, s);
            let x2 = self.x_in_row(row, e) + if crosses { newline } else { px(0.0) };
            out.push(Bounds::new(
                point(x1, self.line_height * r as f32),
                size(x2 - x1, self.line_height),
            ));
        }
        out
    }
}

fn empty_run() -> TextRun {
    TextRun {
        len: 0,
        font: gpui::font(".SystemUIFont"),
        color: gpui::Hsla::default(),
        background_color: None,
        underline: None,
        strikethrough: None,
    }
}

#[cfg(test)]
mod tests {
    use super::{line_end, line_start};

    #[test]
    fn line_bounds_stop_at_newlines() {
        // TEST_POINT: Home and End in a multi-line field act on the text line holding the caret.
        let text = "one\ntwo\n\nfour";
        assert_eq!((line_start(text, 5), line_end(text, 5)), (4, 7));
        assert_eq!((line_start(text, 8), line_end(text, 8)), (8, 8));
        assert_eq!((line_start(text, 0), line_end(text, 0)), (0, 3));
        assert_eq!(
            (line_start(text, text.len()), line_end(text, text.len())),
            (9, text.len())
        );
    }
}
