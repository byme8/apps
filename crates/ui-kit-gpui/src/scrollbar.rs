use gpui::{
    Along, Axis, Bounds, Div, ElementId, IntoElement, ListState, Orientation, Pixels, Point, Role,
    ScrollHandle, Stateful, div, point, prelude::*, px, size,
};

use std::any::TypeId;
use std::cell::RefCell;
use std::sync::Arc;

use crate::scrollbar_paint::Bar;

pub const THUMB_WIDTH: f32 = 3.0;
pub const THUMB_WIDTH_EXPANDED: f32 = 6.0;
pub const TRACK_WIDTH: f32 = 8.0;
pub const HIT_WIDTH: f32 = 14.0;
pub const END_INSET: f32 = 2.0;
pub const THUMB_MIN_LENGTH: f32 = 24.0;
pub const HOLD: f64 = 1.0;
pub const FADE: f64 = 0.15;
pub const REPEAT_DELAY: f64 = 0.5;
pub const REPEAT_INTERVAL: f64 = 0.05;

struct Quiet {
    kind: TypeId,
    offset: Point<Pixels>,
    current: Box<dyn Fn() -> Point<Pixels>>,
}

thread_local! {
    static QUIET: RefCell<Vec<Quiet>> = const { RefCell::new(Vec::new()) };
}

pub fn quietly<S: ScrollSource, R>(source: &S, scroll: impl FnOnce() -> R) -> R {
    let result = scroll();
    let watched = source.clone();
    let (kind, offset) = (TypeId::of::<S>(), source.offset());
    QUIET.with(|q| {
        let mut q = q.borrow_mut();
        q.retain(|e| (e.current)() == e.offset && (e.kind, e.offset) != (kind, offset));
        q.push(Quiet {
            kind,
            offset,
            current: Box::new(move || watched.offset()),
        });
    });
    result
}

pub(crate) fn is_quiet<S: ScrollSource>(source: &S) -> bool {
    let offset = source.offset();
    QUIET.with(|q| {
        let mut q = q.borrow_mut();
        q.retain(|e| (e.current)() == e.offset);
        q.iter()
            .any(|e| e.kind == TypeId::of::<S>() && e.offset == offset)
    })
}

pub trait ScrollSource: Clone + 'static {
    fn offset(&self) -> Point<Pixels>;
    fn max_offset(&self) -> Point<Pixels>;
    fn set_offset(&self, offset: Point<Pixels>);
    fn drag_started(&self) {}
    fn drag_ended(&self) {}
}

impl ScrollSource for ScrollHandle {
    fn offset(&self) -> Point<Pixels> {
        ScrollHandle::offset(self)
    }

    fn max_offset(&self) -> Point<Pixels> {
        ScrollHandle::max_offset(self)
    }

    fn set_offset(&self, offset: Point<Pixels>) {
        ScrollHandle::set_offset(self, offset);
    }
}

impl ScrollSource for ListState {
    fn offset(&self) -> Point<Pixels> {
        self.scroll_px_offset_for_scrollbar()
    }

    fn max_offset(&self) -> Point<Pixels> {
        self.max_offset_for_scrollbar()
    }

    fn set_offset(&self, offset: Point<Pixels>) {
        self.set_offset_from_scrollbar(offset);
    }

    fn drag_started(&self) {
        self.scrollbar_drag_started();
    }

    fn drag_ended(&self) {
        self.scrollbar_drag_ended();
    }
}

pub struct Scrollbar<S> {
    id: ElementId,
    source: S,
    axis: Axis,
    end_cut: f32,
    persistent: bool,
}

pub fn scrollbar<S: ScrollSource>(id: impl Into<ElementId>, source: S) -> Scrollbar<S> {
    Scrollbar {
        id: id.into(),
        source,
        axis: Axis::Vertical,
        end_cut: 0.0,
        persistent: false,
    }
}

impl<S: ScrollSource> Scrollbar<S> {
    pub fn horizontal(mut self) -> Self {
        self.axis = Axis::Horizontal;
        self
    }

    pub fn end_cut(mut self, cut: f32) -> Self {
        self.end_cut = cut;
        self
    }

    pub fn persistent(mut self) -> Self {
        self.persistent = true;
        self
    }
}

pub fn scroll_area<S: ScrollSource>(
    id: impl Into<ElementId>,
    source: S,
    content: impl IntoElement,
) -> Div {
    let id = id.into();
    div()
        .relative()
        .flex()
        .flex_col()
        .flex_1()
        .min_w_0()
        .min_h_0()
        .child(content)
        .child(scrollbar(
            ElementId::NamedChild(Arc::new(id), "bar".into()),
            source,
        ))
}

pub fn scroll_area_xy<V: ScrollSource, H: ScrollSource>(
    id: impl Into<ElementId>,
    vertical: V,
    vertical_top: f32,
    horizontal: H,
    content: impl IntoElement,
) -> Div {
    xy_area(
        id.into(),
        vertical,
        vertical_top,
        horizontal,
        false,
        content,
    )
}

pub fn scroll_area_xy_persistent_x<V: ScrollSource, H: ScrollSource>(
    id: impl Into<ElementId>,
    vertical: V,
    vertical_top: f32,
    horizontal: H,
    content: impl IntoElement,
) -> Div {
    xy_area(id.into(), vertical, vertical_top, horizontal, true, content)
}

fn xy_area<V: ScrollSource, H: ScrollSource>(
    id: ElementId,
    vertical: V,
    vertical_top: f32,
    horizontal: H,
    persistent_x: bool,
    content: impl IntoElement,
) -> Div {
    let id = Arc::new(id);
    let vertical_shown = f32::from(vertical.max_offset().y) > 0.0;
    let horizontal_shown = f32::from(horizontal.max_offset().x) > 0.0;
    let corner = |shown: bool| if shown { HIT_WIDTH } else { 0.0 };
    let rows_bar = div()
        .absolute()
        .top(px(vertical_top))
        .left_0()
        .right_0()
        .bottom_0()
        .child(
            scrollbar(ElementId::NamedChild(id.clone(), "y-bar".into()), vertical)
                .end_cut(corner(horizontal_shown)),
        );
    let cut = corner(vertical_shown);
    let x_bar = scrollbar(ElementId::NamedChild(id, "x-bar".into()), horizontal)
        .horizontal()
        .end_cut(cut);
    let x_bar = if persistent_x {
        x_bar.persistent()
    } else {
        x_bar
    };
    div()
        .relative()
        .flex()
        .flex_col()
        .flex_1()
        .min_w_0()
        .min_h_0()
        .child(content)
        .child(rows_bar)
        .child(x_bar)
}

impl<S: ScrollSource> IntoElement for Scrollbar<S> {
    type Element = Stateful<Div>;

    fn into_element(self) -> Self::Element {
        let axis = self.axis;
        let offset = f64::from(-f32::from(self.source.offset().along(axis)));
        let max = f64::from(f32::from(self.source.max_offset().along(axis)));
        let node = (max > 0.0).then(|| {
            let strip = div()
                .id("scrollbar")
                .role(Role::ScrollBar)
                .aria_min_numeric_value(0.0)
                .aria_max_numeric_value(max)
                .aria_numeric_value(offset.clamp(0.0, max))
                .absolute()
                .right_0()
                .bottom_0();
            match axis {
                Axis::Vertical => strip
                    .aria_orientation(Orientation::Vertical)
                    .top_0()
                    .w(px(TRACK_WIDTH)),
                Axis::Horizontal => strip
                    .aria_orientation(Orientation::Horizontal)
                    .left_0()
                    .h(px(TRACK_WIDTH)),
            }
        });
        div()
            .id(self.id)
            .absolute()
            .inset_0()
            .child(Bar {
                source: self.source,
                axis,
                end_cut: self.end_cut,
                persistent: self.persistent,
            })
            .children(node)
    }
}

#[derive(Clone, Copy, Debug)]
pub(crate) struct Geometry {
    pub axis: Axis,
    pub area: Bounds<Pixels>,
    pub len: f32,
    pub thumb: f32,
    pub thumb_len: f32,
    pub view: f32,
    pub track: f32,
    pub max: f32,
}

impl Geometry {
    pub fn new(area: Bounds<Pixels>, axis: Axis, offset: f32, max: f32, end_cut: f32) -> Self {
        let view = f32::from(area.size.along(axis));
        let track = (view - end_cut).max(0.0);
        let len = (track - 2.0 * END_INSET).max(0.0);
        let thumb_len = (len * view / (view + max)).max(THUMB_MIN_LENGTH).min(len);
        let fraction = if max > 0.0 {
            (-offset / max).clamp(0.0, 1.0)
        } else {
            0.0
        };
        Self {
            axis,
            area,
            len,
            thumb: END_INSET + (len - thumb_len) * fraction,
            thumb_len,
            view,
            track,
            max,
        }
    }

    pub fn along(&self, position: Point<Pixels>) -> f32 {
        f32::from(position.along(self.axis) - self.area.origin.along(self.axis))
    }

    pub fn offset_for_thumb_at(&self, thumb: f32) -> f32 {
        let travel = self.len - self.thumb_len;
        if travel <= 0.0 {
            return 0.0;
        }
        -((thumb - END_INSET) / travel).clamp(0.0, 1.0) * self.max
    }

    pub fn strip(&self) -> Bounds<Pixels> {
        self.rect(0.0, self.track, 0.0, TRACK_WIDTH)
    }

    pub fn hit_strip(&self) -> Bounds<Pixels> {
        self.rect(0.0, self.track, 0.0, HIT_WIDTH)
    }

    pub fn thumb_rect(&self, width: f32) -> Bounds<Pixels> {
        self.rect(
            self.thumb,
            self.thumb_len,
            (TRACK_WIDTH - width) / 2.0,
            width,
        )
    }

    fn rect(&self, start: f32, len: f32, inset: f32, width: f32) -> Bounds<Pixels> {
        let cross = self.axis.invert();
        let far = f32::from(self.area.origin.along(cross) + self.area.size.along(cross));
        let a = f32::from(self.area.origin.along(self.axis)) + start;
        let c = far - inset - width;
        match self.axis {
            Axis::Vertical => Bounds::new(point(px(c), px(a)), size(px(width), px(len))),
            Axis::Horizontal => Bounds::new(point(px(a), px(c)), size(px(len), px(width))),
        }
    }
}
