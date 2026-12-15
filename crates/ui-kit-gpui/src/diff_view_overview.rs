use std::cell::Cell;
use std::rc::Rc;

use gpui::{
    App, Bounds, MouseButton, Pixels, Point, Rgba, Window, canvas, div, fill, point, prelude::*,
    px, size,
};

use crate::diff_view_row::{DiffFills, ROW_HEIGHT};
use crate::scrollbar::ScrollSource;
use crate::theme::{self, palette};

pub const OVERVIEW_WIDTH: f32 = 12.0;
pub const MARK_MIN: f32 = 2.0;

#[derive(Clone, Default)]
pub struct HScroll(Rc<Cell<(f32, f32)>>);

impl HScroll {
    pub fn x(&self) -> f32 {
        self.0.get().0
    }

    pub fn set_max(&self, max: f32) {
        let (x, _) = self.0.get();
        let max = max.max(0.0);
        self.0.set((x.clamp(0.0, max), max));
    }

    pub fn scroll_by(&self, dx: f32) -> bool {
        let (x, max) = self.0.get();
        let next = (x + dx).clamp(0.0, max);
        self.0.set((next, max));
        next != x
    }
}

impl ScrollSource for HScroll {
    fn offset(&self) -> Point<Pixels> {
        point(px(-self.x()), px(0.0))
    }

    fn max_offset(&self) -> Point<Pixels> {
        point(px(self.0.get().1), px(0.0))
    }

    fn set_offset(&self, offset: Point<Pixels>) {
        let (_, max) = self.0.get();
        self.0.set(((-f32::from(offset.x)).clamp(0.0, max), max));
    }
}

#[derive(Clone, Copy, Debug)]
pub struct Mark {
    pub at: u32,
    pub len: u32,
    pub removed: bool,
    pub added: bool,
}

pub(crate) fn mark_scale(strip_height: f32, total: u32) -> f32 {
    (strip_height / total.max(1) as f32).min(ROW_HEIGHT)
}

pub(crate) fn pick_fraction(y: f32, strip_height: f32, total: u32) -> f32 {
    let extent = (total.max(1) as f32 * mark_scale(strip_height, total)).max(1.0);
    (y / extent).clamp(0.0, 1.0)
}

fn mark_colors() -> (Rgba, Rgba) {
    let p = palette();
    let strength = DiffFills::active().word;
    (
        theme::tint(p.danger, strength),
        theme::tint(p.success, strength),
    )
}

pub(crate) fn overview(
    total: u32,
    marks: Rc<Vec<Mark>>,
    hits: Rc<Vec<u32>>,
    on_pick: impl Fn(f32, &mut Window, &mut App) + 'static,
) -> impl IntoElement {
    let p = palette();
    let area = Rc::new(Cell::new(Bounds::<Pixels>::default()));
    let seen = area.clone();
    div()
        .id("diff-overview")
        .flex_none()
        .w(px(OVERVIEW_WIDTH))
        .h_full()
        .border_l_1()
        .border_color(p.line)
        .cursor_pointer()
        .on_mouse_down(MouseButton::Left, move |e, window, cx| {
            let b = seen.get();
            let h = f32::from(b.size.height).max(1.0);
            on_pick(
                pick_fraction(f32::from(e.position.y - b.origin.y), h, total),
                window,
                cx,
            );
        })
        .child(
            canvas(
                move |b, _, _| area.set(b),
                move |b, (), window, _| paint(b, total, &marks, &hits, window),
            )
            .size_full(),
        )
}

fn paint(b: Bounds<Pixels>, total: u32, marks: &[Mark], hits: &[u32], window: &mut Window) {
    if total == 0 {
        return;
    }
    let p = palette();
    let (removed, added) = mark_colors();
    let (x, top) = (f32::from(b.origin.x) + 2.0, f32::from(b.origin.y));
    let (w, h) = (f32::from(b.size.width) - 4.0, f32::from(b.size.height));
    let scale = mark_scale(h, total);
    let mut quad = |left: f32, width: f32, y: f32, height: f32, color: Rgba| {
        window.paint_quad(fill(
            Bounds::new(point(px(left), px(y)), size(px(width), px(height))),
            color,
        ));
    };
    let half = w / 2.0;
    let mut last = f32::MIN;
    for m in marks {
        let y = top + m.at as f32 * scale;
        let height = (m.len as f32 * scale).max(MARK_MIN);
        if y + height <= last {
            continue;
        }
        last = y + height;
        match (m.removed, m.added) {
            (true, true) => {
                quad(x, half, y, height, removed);
                quad(x + half, half, y, height, added);
            }
            (true, false) => quad(x, w, y, height, removed),
            _ => quad(x, w, y, height, added),
        }
    }
    let mut last = f32::MIN;
    for &row in hits {
        let y = (top + row as f32 * scale).floor();
        if y <= last {
            continue;
        }
        last = y;
        quad(x + w / 3.0, w / 3.0, y, MARK_MIN, p.accent);
    }
}
