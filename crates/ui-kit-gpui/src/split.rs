use std::cell::Cell;
use std::rc::Rc;

use gpui::{
    App, Axis, ClickEvent, Context, CursorStyle, Div, ElementId, Empty, IntoElement, MouseButton,
    Render, SharedString, Stateful, Window, div, prelude::*, px, relative,
};

use crate::theme::{palette, stroke};

const HIT_ZONE: f32 = 9.0;

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum SplitSize {
    Ratio(f32),
    Fixed(f32),
}

struct Inner {
    axis: Axis,
    size: Cell<SplitSize>,
    default: SplitSize,
    min_first: f32,
    min_second: Cell<f32>,
    dragging: Cell<bool>,
    grab: Cell<f32>,
}

#[derive(Clone)]
pub struct SplitState(Rc<Inner>);

impl SplitState {
    pub fn new(axis: Axis, default: SplitSize, min_first: f32, min_second: f32) -> Self {
        Self(Rc::new(Inner {
            axis,
            size: Cell::new(default),
            default,
            min_first,
            min_second: Cell::new(min_second),
            dragging: Cell::new(false),
            grab: Cell::new(0.0),
        }))
    }

    pub fn ratio(axis: Axis, ratio: f32, min_first: f32, min_second: f32) -> Self {
        Self::new(axis, SplitSize::Ratio(ratio), min_first, min_second)
    }

    pub fn fixed(axis: Axis, first_px: f32, min_first: f32, min_second: f32) -> Self {
        Self::new(axis, SplitSize::Fixed(first_px), min_first, min_second)
    }

    pub fn size(&self) -> SplitSize {
        self.0.size.get()
    }

    pub fn set_size(&self, size: SplitSize) {
        self.0.size.set(size);
    }

    pub fn reset(&self) {
        self.0.size.set(self.0.default);
    }

    pub fn dragging(&self) -> bool {
        self.0.dragging.get()
    }

    fn id(&self) -> usize {
        Rc::as_ptr(&self.0) as usize
    }

    pub fn min_extent(&self) -> f32 {
        self.0.min_first + stroke::HAIRLINE + self.0.min_second.get()
    }

    pub fn set_min_second(&self, min: f32) {
        self.0.min_second.set(min);
    }

    pub fn resolved_first(&self, total: f32) -> f32 {
        let wanted = match self.size() {
            SplitSize::Fixed(v) => v,
            SplitSize::Ratio(r) => r * total,
        };
        self.clamp_first(wanted, total)
    }

    fn clamp_first(&self, first: f32, total: f32) -> f32 {
        let hi = (total - stroke::HAIRLINE - self.0.min_second.get()).max(self.0.min_first);
        first.clamp(self.0.min_first, hi)
    }

    fn drag_to(&self, along: f32, total: f32) {
        let first = self.clamp_first(along, total).round();
        let size = match self.0.size.get() {
            SplitSize::Fixed(_) => SplitSize::Fixed(first),
            SplitSize::Ratio(_) => SplitSize::Ratio(first / total.max(1.0)),
        };
        self.0.size.set(size);
    }
}

#[derive(Clone, Copy)]
struct SplitDrag {
    id: usize,
}

struct NoGhost;

impl Render for NoGhost {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        Empty
    }
}

fn cursor(axis: Axis) -> CursorStyle {
    match axis {
        Axis::Horizontal => CursorStyle::ResizeColumn,
        Axis::Vertical => CursorStyle::ResizeRow,
    }
}

fn pane(axis: Axis, content: impl IntoElement, min: f32) -> Div {
    let d = div().overflow_hidden().min_w_0().min_h_0().child(content);
    match axis {
        Axis::Horizontal => d.min_w(px(min)).h_full(),
        Axis::Vertical => d.min_h(px(min)).w_full(),
    }
}

fn divider(id: ElementId, state: &SplitState) -> Stateful<Div> {
    let p = palette();
    let axis = state.0.axis;
    let group = SharedString::from(format!("split-{}", state.id()));
    let drag = SplitDrag { id: state.id() };
    let (start, reset) = (state.clone(), state.clone());
    let line = div()
        .absolute()
        .bg(p.line)
        .group_hover(group.clone(), |s| s.bg(p.line_strong));
    let line = if state.dragging() {
        line.bg(p.accent)
    } else {
        line
    };
    let zone = div()
        .id((id.clone(), "hit"))
        .group(group)
        .absolute()
        .occlude()
        .cursor(cursor(axis))
        .on_drag(drag, move |_, offset, _, cx| {
            let along = match axis {
                Axis::Horizontal => offset.x,
                Axis::Vertical => offset.y,
            };
            start
                .0
                .grab
                .set(f32::from(along) - (HIT_ZONE - stroke::HAIRLINE) / 2.0);
            start.0.dragging.set(true);
            let ghost = cx.new(|_| NoGhost);
            let end = start.clone();
            cx.observe_release(&ghost, move |_, _| end.0.dragging.set(false))
                .detach();
            ghost
        })
        .on_click(move |e: &ClickEvent, window, cx| {
            cx.stop_propagation();
            if e.click_count() == 2 {
                reset.reset();
                window.refresh();
            }
        })
        .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation());
    let base = div().id(id).relative().flex_none().bg(p.line);
    let inset = (HIT_ZONE - stroke::HAIRLINE) / 2.0;
    match axis {
        Axis::Horizontal => base.w(px(stroke::HAIRLINE)).h_full().child(
            zone.top_0()
                .h_full()
                .left(px(-inset))
                .w(px(HIT_ZONE))
                .child(
                    line.top_0()
                        .h_full()
                        .left(px(inset))
                        .w(px(stroke::HAIRLINE)),
                ),
        ),
        Axis::Vertical => base.h(px(stroke::HAIRLINE)).w_full().child(
            zone.left_0()
                .w_full()
                .top(px(-inset))
                .h(px(HIT_ZONE))
                .child(
                    line.left_0()
                        .w_full()
                        .top(px(inset))
                        .h(px(stroke::HAIRLINE)),
                ),
        ),
    }
}

pub fn split(
    id: impl Into<ElementId>,
    state: &SplitState,
    first: impl IntoElement,
    second: impl IntoElement,
) -> Stateful<Div> {
    let id: ElementId = id.into();
    let axis = state.0.axis;
    let (sid, st) = (state.id(), state.clone());
    let mut a = pane(axis, first, state.0.min_first).flex_shrink(1.0);
    a = match (axis, state.size()) {
        (Axis::Horizontal, SplitSize::Ratio(r)) => a.w(relative(r)),
        (Axis::Horizontal, SplitSize::Fixed(v)) => a.w(px(v)),
        (Axis::Vertical, SplitSize::Ratio(r)) => a.h(relative(r)),
        (Axis::Vertical, SplitSize::Fixed(v)) => a.h(px(v)),
    };
    let b = pane(axis, second, state.0.min_second.get()).flex_1();
    let root = div().id(id.clone()).flex().size_full().min_w_0().min_h_0();
    let root = match axis {
        Axis::Horizontal => root,
        Axis::Vertical => root.flex_col(),
    };
    root.child(a)
        .child(divider((id, "divider").into(), state))
        .child(b)
        .on_drag_move::<SplitDrag>(move |e, window, cx: &mut App| {
            if e.drag(cx).id != sid {
                return;
            }
            let (pos, origin, total) = match axis {
                Axis::Horizontal => (e.event.position.x, e.bounds.origin.x, e.bounds.size.width),
                Axis::Vertical => (e.event.position.y, e.bounds.origin.y, e.bounds.size.height),
            };
            st.drag_to(f32::from(pos - origin) - st.0.grab.get(), f32::from(total));
            if cx.active_drag_cursor_style() != Some(cursor(axis)) {
                cx.set_active_drag_cursor_style(cursor(axis), window);
            }
            window.refresh();
        })
}

#[cfg(test)]
#[path = "split_tests.rs"]
mod tests;
