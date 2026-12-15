use std::ops::Range;

use gpui::{Context, ScrollStrategy};

use crate::diff_view::{DiffView, Hit};
use crate::diff_view_inline::columns;
use crate::diff_view_model::{NONE, Shown, Side};
use crate::diff_view_row::ROW_HEIGHT;

impl DiffView {
    pub fn next_match(&mut self, cx: &mut Context<Self>) -> Option<usize> {
        self.step_match(true, cx)
    }

    pub fn prev_match(&mut self, cx: &mut Context<Self>) -> Option<usize> {
        self.step_match(false, cx)
    }

    pub fn next_change(&mut self, cx: &mut Context<Self>) -> bool {
        self.step_change(true, cx)
    }

    pub fn prev_change(&mut self, cx: &mut Context<Self>) -> bool {
        self.step_change(false, cx)
    }

    pub(crate) fn scroll_to_fraction(&mut self, fraction: f32, cx: &mut Context<Self>) {
        let total = self.wrap.lines.len();
        let ix = ((fraction * total as f32) as usize).min(total.saturating_sub(1));
        self.scroll.scroll_to_item(ix, ScrollStrategy::Center);
        cx.notify();
    }

    fn scroll_to_shown(&self, ix: usize) {
        self.scroll
            .scroll_to_item(self.wrap.span(ix).start, ScrollStrategy::Center);
    }

    fn view(&self) -> Range<usize> {
        let base = self.scroll.0.borrow().base_handle.clone();
        let top = (f32::from(-base.offset().y) / ROW_HEIGHT).max(0.0) as usize;
        let height = f32::from(base.bounds().size.height);
        let bottom = top + ((height / ROW_HEIGHT) as usize).max(1);
        let shown = |line: usize| {
            self.wrap
                .shown_at(line)
                .map_or(self.shown.len(), |(s, _)| s)
        };
        shown(top)..shown(bottom - 1) + 1
    }

    fn step_change(&mut self, forward: bool, cx: &mut Context<Self>) -> bool {
        let view = self.view();
        let at = |c: usize| self.changes[c] as usize;
        let anchor = self.current_change.filter(|&c| view.contains(&at(c)));
        let target = match (anchor, forward) {
            (Some(c), true) => (c + 1 < self.changes.len()).then_some(c + 1),
            (Some(c), false) => c.checked_sub(1),
            (None, true) => (0..self.changes.len()).find(|&c| at(c) >= view.start),
            (None, false) => (0..self.changes.len()).rfind(|&c| at(c) < view.start),
        };
        let Some(target) = target else { return false };
        self.current_change = Some(target);
        self.scroll_to_shown(at(target));
        cx.notify();
        true
    }

    fn step_match(&mut self, forward: bool, cx: &mut Context<Self>) -> Option<usize> {
        let n = self.hits.len();
        if n == 0 {
            return None;
        }
        let start = self.view().start as u32;
        let shown_at = |h: &Hit| self.to_shown[h.row as usize];
        let next = match (self.current_hit, forward) {
            (Some(i), true) => (i + 1) % n,
            (Some(i), false) => (i + n - 1) % n,
            (None, true) => self
                .hits
                .iter()
                .position(|h| shown_at(h) >= start)
                .unwrap_or(0),
            (None, false) => self
                .hits
                .iter()
                .rposition(|h| shown_at(h) < start)
                .unwrap_or(n - 1),
        };
        self.current_hit = Some(next);
        self.reveal_hit(next);
        cx.notify();
        Some(next)
    }

    fn reveal_hit(&mut self, hit: usize) {
        let row = self.hits[hit].row as usize;
        if let Shown::Fold { start, .. } = self.shown[self.to_shown[row] as usize] {
            self.expanded.insert(start);
            self.refresh_shown();
        }
        let ix = self.to_shown[row];
        if ix != NONE {
            self.scroll_to_shown(ix as usize);
        }
        if self.wrap.active() {
            return;
        }
        let h = &self.hits[hit];
        let line = match h.side {
            Side::Old => &self.old[h.line as usize],
            Side::New => &self.new[h.line as usize],
        };
        let (from, to) = (
            columns(&line[..h.range.start]),
            columns(&line[..h.range.end]),
        );
        let (left, right) = (from as f32 * self.char_width, to as f32 * self.char_width);
        let x = self.hscroll.x();
        if left < x || right > x + self.text_width {
            self.hscroll.scroll_by(left - self.text_width / 3.0 - x);
        }
    }
}
