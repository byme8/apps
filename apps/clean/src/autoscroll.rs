use std::time::Instant;

use gpui::{
    AnyElement, DispatchPhase, MouseButton, MouseDownEvent, MouseUpEvent, Pixels, Point,
    ScrollHandle, WeakEntity, anchored, canvas, deferred, div, point, prelude::*, px,
};

use crate::app::DiskView;
use crate::theme;
use crate::tree::NodeId;

const DEAD_ZONE: f32 = 8.0;
const SPEED_PER_POINT: f32 = 10.0;
const LONGEST_STEP_SECONDS: f32 = 0.05;
const MARK_SIZE: f32 = 22.0;
const MARK_DOT: f32 = 4.0;

pub struct AutoScroll {
    origin: Point<Pixels>,
    pub column: Option<(usize, NodeId)>,
    last_step: Instant,
    dragged: bool,
}

pub fn velocity(distance: f32) -> f32 {
    let past_dead_zone = (distance.abs() - DEAD_ZONE).max(0.0);
    past_dead_zone * SPEED_PER_POINT * distance.signum()
}

pub fn advance(scrolled: f32, velocity: f32, seconds: f32, furthest: f32) -> f32 {
    (scrolled + velocity * seconds).clamp(0.0, furthest.max(0.0))
}

impl AutoScroll {
    pub fn new(origin: Point<Pixels>, column: Option<(usize, NodeId)>) -> Self {
        Self {
            origin,
            column,
            last_step: Instant::now(),
            dragged: false,
        }
    }

    pub fn step(
        &mut self,
        pointer: Point<Pixels>,
        strip: &ScrollHandle,
        list: Option<&ScrollHandle>,
    ) {
        let seconds = self
            .last_step
            .elapsed()
            .as_secs_f32()
            .min(LONGEST_STEP_SECONDS);
        self.last_step = Instant::now();
        let across = velocity(f32::from(pointer.x - self.origin.x));
        let down = velocity(f32::from(pointer.y - self.origin.y));
        self.dragged |= across != 0.0 || down != 0.0;
        let at = strip.offset();
        let x = advance(
            -f32::from(at.x),
            across,
            seconds,
            f32::from(strip.max_offset().x),
        );
        strip.set_offset(point(px(-x), at.y));
        if let Some(list) = list {
            let at = list.offset();
            let y = advance(
                -f32::from(at.y),
                down,
                seconds,
                f32::from(list.max_offset().y),
            );
            list.set_offset(point(at.x, px(-y)));
        }
    }

    pub fn overlay(&self, view: WeakEntity<DiskView>) -> AnyElement {
        let p = theme::palette();
        let mark = div()
            .flex()
            .items_center()
            .justify_center()
            .size(px(MARK_SIZE))
            .rounded_full()
            .bg(p.panel)
            .border_1()
            .border_color(p.line_strong)
            .child(div().size(px(MARK_DOT)).rounded_full().bg(p.text_dim));
        let half = px(MARK_SIZE / 2.0);
        let ends = canvas(
            |_, _, _| (),
            move |_, _, window, _| {
                let on_up = view.clone();
                window.on_mouse_event(move |ev: &MouseUpEvent, phase, _, cx| {
                    if phase == DispatchPhase::Capture && ev.button == MouseButton::Middle {
                        let _ = on_up.update(cx, |view, cx| {
                            if view.columns.auto.as_ref().is_some_and(|a| a.dragged) {
                                view.columns.auto = None;
                            }
                            cx.notify();
                        });
                    }
                });
                window.on_mouse_event(move |_: &MouseDownEvent, phase, _, cx| {
                    if phase == DispatchPhase::Capture {
                        let _ = view.update(cx, |view, cx| {
                            view.columns.auto = None;
                            cx.notify();
                        });
                        cx.stop_propagation();
                    }
                });
            },
        )
        .absolute()
        .size_0();
        div()
            .child(ends)
            .child(
                deferred(
                    anchored()
                        .position(point(self.origin.x - half, self.origin.y - half))
                        .child(mark),
                )
                .with_priority(1),
            )
            .into_any_element()
    }
}

#[cfg(test)]
#[path = "autoscroll_tests.rs"]
mod tests;
