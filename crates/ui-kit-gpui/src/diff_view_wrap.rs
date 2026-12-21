use std::ops::Range;
use std::rc::Rc;

use gpui::Context;

use crate::diff_view::DiffView;
use crate::diff_view_inline::TAB_WIDTH;
use crate::diff_view_model::{DiffMode, Shown};
use crate::diff_view_overview::Mark;
use crate::diff_view_row::TEXT_PAD;

pub const MIN_WRAP_COLUMNS: usize = 8;

pub type Segment = (Range<usize>, usize);

pub fn wrap(line: &str, width: usize) -> Vec<Segment> {
    let width = width.max(1);
    let mut out = Vec::new();
    let (mut start, mut start_col, mut col) = (0, 0, 0);
    let mut brk: Option<(usize, usize)> = None;
    for (i, c) in line.char_indices() {
        let w = if c == '\t' {
            TAB_WIDTH - col % TAB_WIDTH
        } else {
            1
        };
        let space = c.is_whitespace();
        if !space && i > start && col + w - start_col > width {
            let (at, at_col) = brk
                .filter(|&(b, _)| b > start && b <= i)
                .unwrap_or((i, col));
            out.push((start..at, start_col));
            (start, start_col, brk) = (at, at_col, None);
        }
        col += w;
        if space {
            brk = Some((i + c.len_utf8(), col));
        }
    }
    out.push((start..line.len(), start_col));
    out
}

#[derive(Default)]
pub(crate) struct Wrap {
    pub on: bool,
    pub cols: usize,
    pub lines: Vec<(u32, u32)>,
    pub first: Vec<u32>,
}

impl Wrap {
    pub fn active(&self) -> bool {
        self.on && self.cols > 0
    }

    pub fn span(&self, shown: usize) -> Range<usize> {
        let start = self
            .first
            .get(shown)
            .map_or(self.lines.len(), |&f| f as usize);
        let end = self
            .first
            .get(shown + 1)
            .map_or(self.lines.len(), |&f| f as usize);
        start..end
    }

    pub fn shown_at(&self, line: usize) -> Option<(usize, usize)> {
        self.lines
            .get(line)
            .map(|&(s, seg)| (s as usize, seg as usize))
    }

    pub fn marks(&self, marks: &[Mark]) -> Vec<Mark> {
        marks
            .iter()
            .map(|m| {
                let span = self.span(m.at as usize);
                let end = self.span((m.at + m.len.max(1)) as usize - 1).end;
                Mark {
                    at: span.start as u32,
                    len: (end - span.start) as u32,
                    ..*m
                }
            })
            .collect()
    }

    pub fn rows(&self, shown: &[u32]) -> Vec<u32> {
        shown
            .iter()
            .map(|&s| self.span(s as usize).start as u32)
            .collect()
    }
}

impl DiffView {
    pub fn shown_rows(&self) -> usize {
        self.wrap.lines.len()
    }

    pub fn wrap(&self) -> bool {
        self.wrap.on
    }

    pub fn set_wrap(&mut self, on: bool, cx: &mut Context<Self>) {
        if on != self.wrap.on {
            self.wrap.on = on;
            self.refresh_display();
            cx.notify();
        }
    }

    pub(crate) fn fit_wrap(&mut self) {
        let cols = ((self.text_width - 2.0 * TEXT_PAD) / self.char_width.max(1.0))
            .floor()
            .max(0.0) as usize;
        let cols = if self.text_width > 0.0 {
            cols.max(MIN_WRAP_COLUMNS)
        } else {
            0
        };
        if self.wrap.on && cols != self.wrap.cols {
            self.wrap.cols = cols;
            self.refresh_display();
        }
    }

    pub(crate) fn overview_marks(&self) -> Rc<Vec<Mark>> {
        if self.wrap.active() {
            Rc::new(self.wrap.marks(&self.marks))
        } else {
            self.marks.clone()
        }
    }

    pub(crate) fn overview_hits(&self) -> Rc<Vec<u32>> {
        if self.wrap.active() {
            Rc::new(self.wrap.rows(&self.hit_rows))
        } else {
            self.hit_rows.clone()
        }
    }

    pub(crate) fn segment(&self, line: &str, seg: usize) -> Option<Segment> {
        if !self.wrap.active() {
            return None;
        }
        let mut parts = wrap(line, self.wrap.cols);
        let last = parts.len() - 1;
        Some(if seg <= last {
            parts.swap_remove(seg)
        } else {
            (line.len()..line.len(), 0)
        })
    }

    fn row_lines(&self, r: u32) -> usize {
        let row = self.rows[r as usize];
        let count = |lines: &[String], l: Option<u32>| {
            l.map_or(1, |l| wrap(&lines[l as usize], self.wrap.cols).len())
        };
        match self.layout() {
            DiffMode::SideBySide => count(&self.old, row.old).max(count(&self.new, row.new)),
            DiffMode::Unified if row.new.is_some() => count(&self.new, row.new),
            DiffMode::Unified => count(&self.old, row.old),
        }
    }

    pub(crate) fn refresh_display(&mut self) {
        let (mut lines, mut first) = (
            Vec::with_capacity(self.shown.len()),
            Vec::with_capacity(self.shown.len()),
        );
        let active = self.wrap.active();
        for (i, s) in self.shown.iter().enumerate() {
            first.push(lines.len() as u32);
            let n = match *s {
                Shown::Row(r) if active => self.row_lines(r),
                _ => 1,
            };
            lines.extend((0..n as u32).map(|seg| (i as u32, seg)));
        }
        (self.wrap.lines, self.wrap.first) = (lines, first);
    }
}
