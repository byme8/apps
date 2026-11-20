use gpui::{Bounds, Pixels, Window, point, px, size};

#[derive(Clone, Copy, PartialEq, Default)]
pub(super) struct Rect {
    pub(super) l: f32,
    pub(super) t: f32,
    pub(super) r: f32,
    pub(super) b: f32,
}

impl Rect {
    pub(super) fn from_bounds(bounds: Bounds<Pixels>) -> Self {
        let l = f32::from(bounds.origin.x);
        let t = f32::from(bounds.origin.y);
        Self {
            l,
            t,
            r: l + f32::from(bounds.size.width),
            b: t + f32::from(bounds.size.height),
        }
    }

    pub(super) fn window(window: &Window) -> Self {
        let viewport = window.viewport_size();
        Self {
            l: 0.0,
            t: 0.0,
            r: f32::from(viewport.width),
            b: f32::from(viewport.height),
        }
    }

    pub(super) fn bounds(self) -> Bounds<Pixels> {
        Bounds::new(
            point(px(self.l), px(self.t)),
            size(px(self.width()), px(self.height())),
        )
    }

    pub(super) fn width(self) -> f32 {
        self.r - self.l
    }

    pub(super) fn height(self) -> f32 {
        self.b - self.t
    }

    pub(super) fn area(self) -> f32 {
        self.width().max(0.0) * self.height().max(0.0)
    }

    pub(super) fn positive(self) -> bool {
        self.width() > 0.0 && self.height() > 0.0
    }

    pub(super) fn finite(self) -> bool {
        [self.l, self.t, self.r, self.b]
            .iter()
            .all(|v| v.is_finite())
    }

    pub(super) fn intersect(self, other: Self) -> Self {
        Self {
            l: self.l.max(other.l),
            t: self.t.max(other.t),
            r: self.r.min(other.r),
            b: self.b.min(other.b),
        }
    }

    pub(super) fn expand(self, by: f32) -> Self {
        Self {
            l: self.l - by,
            t: self.t - by,
            r: self.r + by,
            b: self.b + by,
        }
    }

    pub(super) fn contains_rect(self, other: Self) -> bool {
        self.l <= other.l && self.t <= other.t && self.r >= other.r && self.b >= other.b
    }

    pub(super) fn contains(self, x: f32, y: f32) -> bool {
        x >= self.l && x <= self.r && y >= self.t && y <= self.b
    }

    pub(super) fn center(self) -> (f32, f32) {
        ((self.l + self.r) / 2.0, (self.t + self.b) / 2.0)
    }

    pub(super) fn translate(self, dx: f32, dy: f32) -> Self {
        Self {
            l: self.l + dx,
            t: self.t + dy,
            r: self.r + dx,
            b: self.b + dy,
        }
    }
}
