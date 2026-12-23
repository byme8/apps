use std::ops::Range;
use std::sync::OnceLock;

use gpui::{
    AnyElement, App, Context, Rgba, ScrollEvent, SharedString, Window, div, prelude::*, px,
    uniform_list,
};

use crate::code_excerpt::EMPHASIS_FILL;
use crate::diff_view::DiffView;
use crate::diff_view_inline::{StyleSpan, intra};
use crate::diff_view_model::{DiffMode, NONE, Shown, Side};
use crate::diff_view_overview::overview;
use crate::diff_view_row::{
    Cell, DIVIDER, DiffFills, GUTTER_PAD, Kind, MARKER_WIDTH, Paint, TEXT_PAD, fold_row,
    side_by_side, unified, word_fill,
};
use crate::scrollbar::scrollbar;
use crate::theme::{self, palette, text};

pub const MONO_PREFERENCE: &[&str] = &[
    "SF Mono",
    "Menlo",
    "Cascadia Mono",
    "Consolas",
    "Courier New",
];
pub const MIN_GUTTER_DIGITS: usize = 3;

static MONO: OnceLock<SharedString> = OnceLock::new();

pub fn mono_family(cx: &App) -> SharedString {
    MONO.get_or_init(|| {
        let names = cx.text_system().all_font_names();
        MONO_PREFERENCE
            .iter()
            .find(|want| names.iter().any(|n| n == *want))
            .or(MONO_PREFERENCE.last())
            .copied()
            .unwrap_or("Consolas")
            .into()
    })
    .clone()
}

impl DiffView {
    fn spans(&self, side: Side, line: u32) -> &[StyleSpan] {
        let all = match side {
            Side::Old => &self.old_spans,
            Side::New => &self.new_spans,
        };
        all.get(line as usize).map_or(&[], Vec::as_slice)
    }

    fn ensure_intra(&mut self, old_line: u32) {
        let partner = self.diff.old_partner[old_line as usize];
        if partner == NONE {
            return;
        }
        let (old, new) = (&self.old, &self.new);
        self.intra
            .entry(old_line)
            .or_insert_with(|| intra(&old[old_line as usize], &new[partner as usize]));
    }

    fn cell(&self, row: u32, seg: usize, side: Side, line: u32, changed: bool) -> Cell<'_> {
        let (text, kind, words) = match side {
            Side::Old => (
                self.old[line as usize].as_str(),
                if changed {
                    Kind::Removed
                } else {
                    Kind::Context
                },
                self.intra.get(&line).map(|w| &w.0),
            ),
            Side::New => {
                let partner = self.diff.new_partner[line as usize];
                (
                    self.new[line as usize].as_str(),
                    if changed { Kind::Added } else { Kind::Context },
                    (partner != NONE)
                        .then(|| self.intra.get(&partner))
                        .flatten()
                        .map(|w| &w.1),
                )
            }
        };
        let mut fills: Vec<(Range<usize>, Rgba)> = Vec::new();
        if let (true, Some(words), Some(color)) = (changed, words, word_fill(kind)) {
            fills.extend(words.iter().map(|r| (r.clone(), color)));
        }
        let hits = match side {
            Side::Old => self.old_hits.get(&line),
            Side::New => self.new_hits.get(&line),
        };
        if let Some(hits) = hits {
            let (p, f) = (palette(), DiffFills::active());
            let current = self
                .current_hit()
                .filter(|h| h.row == row && (!changed || h.side == side));
            for r in hits {
                let strong = current.is_some_and(|h| h.range == *r);
                let alpha = if strong { f.hit_current } else { f.hit };
                fills.push((r.clone(), theme::tint(p.accent, alpha)));
            }
        }
        let landing = self.landing_range(row, side);
        if let Some(range) = landing.clone().filter(|r| !r.is_empty()) {
            fills.push((range, theme::tint(palette().accent, EMPHASIS_FILL)));
        }
        if let Some(range) = self.selected_range(row, side, text.len()) {
            fills.push((range, palette().select_text));
        }
        let number = (seg == 0).then_some(line);
        let caret = self
            .select
            .selection
            .filter(|s| {
                self.edit.on
                    && side == Side::New
                    && s.column == self.edit_column()
                    && s.head.row == row
            })
            .map(|s| s.head.offset.min(text.len()));
        let link = self.link_range(row, side);
        let (spans, part, target) = (
            self.spans(side, line),
            self.segment(text, seg),
            landing.is_some(),
        );
        Cell {
            number,
            text,
            kind,
            spans,
            fills,
            part,
            caret,
            link,
            target,
        }
    }

    fn render_row(&mut self, display: usize, paint: Paint, cx: &mut Context<Self>) -> AnyElement {
        let Some((ix, seg)) = self.wrap.shown_at(display) else {
            return div().into_any_element();
        };
        let r = match self.shown[ix] {
            Shown::Fold { start, len } => {
                let view = cx.entity().downgrade();
                return fold_row(("diff-fold", start as usize), len, move |_, cx| {
                    view.update(cx, |this, cx| this.expand(start, cx)).ok();
                })
                .into_any_element();
            }
            Shown::Row(r) => r,
        };
        let row = self.rows[r as usize];
        if row.changed {
            let old = row
                .old
                .or_else(|| row.new.map(|n| self.diff.new_partner[n as usize]));
            if let Some(o) = old.filter(|&o| o != NONE) {
                self.ensure_intra(o);
            }
        }
        let cell = |side: Side, line: Option<u32>| match line {
            Some(l) => self.cell(r, seg, side, l, row.changed),
            None => Cell::filler(),
        };
        match paint.mode {
            DiffMode::SideBySide => {
                side_by_side(cell(Side::Old, row.old), cell(Side::New, row.new), paint)
                    .into_any_element()
            }
            DiffMode::Unified => {
                let shown = if row.new.is_some() {
                    cell(Side::New, row.new)
                } else {
                    cell(Side::Old, row.old)
                };
                unified(row.old.filter(|_| seg == 0), shown, paint).into_any_element()
            }
        }
    }
}

impl Render for DiffView {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let family = mono_family(cx);
        let size = px(text::MONOSPACE);
        let font = window
            .text_system()
            .resolve_font(&gpui::font(family.clone()));
        self.char_width = window
            .text_system()
            .advance(font, size, 'm')
            .map_or(text::MONOSPACE * 0.6, |s| f32::from(s.width));
        let digits = (self.old.len().max(self.new.len()))
            .to_string()
            .len()
            .max(MIN_GUTTER_DIGITS);
        let gutter = digits as f32 * self.char_width + 2.0 * GUTTER_PAD;
        self.select.gutter = gutter;
        let width = f32::from(self.scroll.0.borrow().base_handle.bounds().size.width);
        let layout = self.layout();
        self.text_width = match layout {
            DiffMode::SideBySide => (width - DIVIDER) / 2.0 - gutter - MARKER_WIDTH,
            DiffMode::Unified => width - self.unified_gutters() * gutter - MARKER_WIDTH,
        }
        .max(0.0);
        if width > 0.0 {
            self.fit_wrap();
            let content = (self.widest + 1) as f32 * self.char_width + 2.0 * TEXT_PAD;
            self.hscroll.set_max(if self.wrap.active() {
                0.0
            } else {
                content - self.text_width
            });
        }
        let columns = (f32::from(window.viewport_size().width) / self.char_width.max(1.0)).ceil()
            as usize
            + 2;
        let single = self.contents;
        let focused = self.edit.on && self.select.focus.is_focused(window);
        let paint = Paint {
            mode: layout,
            scroll_x: self.hscroll.x(),
            gutter,
            char_width: self.char_width,
            columns,
            single,
            focused,
        };
        let total = self.wrap.lines.len();
        let list = uniform_list(
            "diff-rows",
            total,
            cx.processor(move |this, range: Range<usize>, _, cx| {
                range
                    .map(|ix| this.render_row(ix, paint, cx))
                    .collect::<Vec<_>>()
            }),
        )
        .track_scroll(&self.scroll)
        .size_full();
        let vertical = self.scroll.0.borrow().base_handle.clone();
        let view = cx.entity().downgrade();
        let pick = move |fraction: f32, _: &mut Window, cx: &mut App| {
            view.update(cx, |this, cx| this.scroll_to_fraction(fraction, cx))
                .ok();
        };
        let root = div().size_full();
        self.selectable(root, cx)
            .flex()
            .overflow_hidden()
            .bg(palette().canvas)
            .font_family(family)
            .text_size(size)
            .on_scroll(cx.listener(|this, e: &ScrollEvent, window, cx| {
                let d = e.delta.pixel_delta(window.line_height());
                let dx = if d.x != px(0.0) {
                    d.x
                } else if e.modifiers.shift {
                    d.y
                } else {
                    px(0.0)
                };
                if this.hscroll.scroll_by(-f32::from(dx)) {
                    cx.notify();
                }
            }))
            .child(
                div()
                    .relative()
                    .flex_1()
                    .min_w_0()
                    .h_full()
                    .child(list)
                    .child(scrollbar("diff-vertical", vertical))
                    .child(scrollbar("diff-horizontal", self.hscroll.clone()).horizontal()),
            )
            .child(overview(
                total as u32,
                self.overview_marks(),
                self.overview_hits(),
                pick,
            ))
    }
}
