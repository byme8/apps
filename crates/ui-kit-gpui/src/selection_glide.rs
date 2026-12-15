use std::time::{Duration, Instant};

use gpui::{Div, Rgba, Styled, div, prelude::*, px, relative};

use crate::motion::Tween;
use crate::selection::RowMark;
use crate::theme::{self, palette, radius};

pub const GLIDE: Duration = Duration::from_millis(80);

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Highlight {
    pub band: Option<f32>,
    pub hide_fill: bool,
}

#[derive(Clone, Debug, Default)]
pub struct Glide {
    origin: Option<Instant>,
    tween: Option<Tween>,
    row: Option<usize>,
}

impl Glide {
    pub fn follow(&mut self, row: Option<usize>, now: Instant) {
        if row == self.row {
            return;
        }
        let origin = *self.origin.get_or_insert(now);
        let t = now.saturating_duration_since(origin).as_secs_f64();
        match (self.row, row, self.tween.as_mut()) {
            (Some(_), Some(to), Some(tween)) => tween.set(to as f64, t),
            (_, Some(to), _) => self.tween = Some(Tween::new(to as f64, GLIDE.as_secs_f64())),
            (_, None, _) => self.tween = None,
        }
        self.row = row;
    }

    pub fn row(&self) -> Option<usize> {
        self.row
    }

    fn secs(&self, now: Instant) -> f64 {
        self.origin
            .map_or(0.0, |o| now.saturating_duration_since(o).as_secs_f64())
    }

    pub fn position(&self, now: Instant) -> Option<f64> {
        self.tween.as_ref().map(|t| t.value(self.secs(now)))
    }

    pub fn moving(&self, now: Instant) -> bool {
        self.tween
            .as_ref()
            .is_some_and(|t| t.moving(self.secs(now)))
    }

    pub fn highlight(&self, row: usize, now: Instant) -> Highlight {
        if !self.moving(now) {
            return Highlight::default();
        }
        let offset = self.position(now).unwrap_or(row as f64) - row as f64;
        Highlight {
            band: (offset.abs() < 1.0).then_some(offset as f32),
            hide_fill: self.row == Some(row),
        }
    }
}

pub const BLURRED_SELECT: f32 = 0.5;

pub fn row_fill(inner: Div, filled: bool, highlight: Highlight, group: &'static str) -> Div {
    row_fill_strength(inner, if filled { 1.0 } else { 0.0 }, highlight, group)
}

pub fn row_fill_mark(inner: Div, mark: RowMark, highlight: Highlight, group: &'static str) -> Div {
    let strength = match mark {
        RowMark::Focused => 1.0,
        RowMark::Selected => BLURRED_SELECT,
        RowMark::Cursor | RowMark::Plain => 0.0,
    };
    row_fill_strength(inner, strength, highlight, group)
}

pub fn row_fill_strength(
    inner: Div,
    strength: f32,
    highlight: Highlight,
    group: &'static str,
) -> Div {
    let p = palette();
    let fill = theme::tint(p.select, strength);
    let inner = inner.relative().overflow_hidden();
    let inner = if strength > 0.0 && !highlight.hide_fill {
        inner.bg(fill)
    } else {
        inner.group_hover(group, move |s| s.bg(p.raised))
    };
    match highlight.band {
        Some(offset) => inner.child(band(offset, if strength > 0.0 { fill } else { p.select })),
        None => inner,
    }
}

fn band(offset: f32, fill: Rgba) -> Div {
    div()
        .absolute()
        .left_0()
        .right_0()
        .h_full()
        .top(relative(offset))
        .rounded(px(radius::ROW))
        .bg(fill)
}
