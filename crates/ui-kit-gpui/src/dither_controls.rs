use gpui::{
    Bounds, Div, ElementId, IntoElement, Pixels, Point, Rgba, Stateful, Window, canvas, div,
    prelude::*, px,
};

use crate::dither::{self, Dot, Surface};
use crate::dither_wave::{Spectrum, shiver};
use crate::motion::ease;
use crate::theme::palette;

pub const TOGGLE_WIDTH: f32 = 44.0;
pub const TOGGLE_HEIGHT: f32 = 24.0;
pub const TOGGLE_KNOB: f32 = 18.0;
pub const TOGGLE_KNOB_INSET: f32 = 3.0;
pub const TOGGLE_TIME: f64 = 0.4;
pub const TOGGLE_FILL_TIME: f64 = 0.55;
pub const WAKE_TIME: f64 = 0.7;
const PITCH: f32 = 2.0;
const NO_BLOOM: (usize, f32) = (0, 0.0);
const TOGGLE_REACH: f32 = 32.0;
const WAKE_PEAK: f32 = 0.3;
const LIGHT_REACH: f32 = 70.0;
const LIGHT_PEAK: f32 = 0.38;

fn flat(color: Rgba) -> Dot {
    Dot {
        size: 1.0,
        color,
        split: 0.0,
        round: false,
    }
}

#[derive(Clone, Copy, Debug)]
pub struct Switch {
    pub on: bool,
    pub at: f64,
}

impl Default for Switch {
    fn default() -> Self {
        Switch::new(false)
    }
}

impl Switch {
    pub fn new(on: bool) -> Switch {
        Switch {
            on,
            at: f64::NEG_INFINITY,
        }
    }

    pub fn toggle(&mut self, now: f64) {
        *self = Switch {
            on: !self.on,
            at: now,
        };
    }

    pub fn shown(&self, now: f64, duration: f64) -> f32 {
        let moved = ease(now - self.at, duration);
        if self.on { moved } else { 1.0 - moved }
    }

    pub fn moving(&self, now: f64, duration: f64) -> bool {
        now - self.at < duration
    }
}

pub fn toggle(
    id: impl Into<ElementId>,
    switch: Switch,
    now: f64,
    surface: &Surface,
) -> Stateful<Div> {
    let p = *palette();
    let knob = TOGGLE_KNOB_INSET
        + switch.shown(now, TOGGLE_TIME) * (TOGGLE_WIDTH - TOGGLE_KNOB - 2.0 * TOGGLE_KNOB_INSET);
    let fill = Spectrum::tone(p.accent).color(0.0, 0.0, 1.0);
    let front = switch.shown(now, TOGGLE_FILL_TIME) * (TOGGLE_WIDTH + TOGGLE_REACH);
    let surface = surface.clone();
    let paint = move |bounds: Bounds<Pixels>, (), window: &mut Window, _: &mut gpui::App| {
        dither::halftone(&surface, bounds, PITCH, NO_BLOOM, window, |c| {
            let (x, y, half) = (
                c.u() * TOGGLE_WIDTH,
                c.v() * TOGGLE_HEIGHT,
                TOGGLE_HEIGHT / 2.0,
            );
            if (x - x.clamp(half, TOGGLE_WIDTH - half)).hypot(y - half) > half {
                return None;
            }
            dither::on((front - x) / TOGGLE_REACH, c.x, c.y).then(|| flat(fill))
        });
    };
    div()
        .id(id)
        .relative()
        .flex_none()
        .w(px(TOGGLE_WIDTH))
        .h(px(TOGGLE_HEIGHT))
        .rounded_full()
        .bg(p.raised)
        .cursor_pointer()
        .child(canvas(|_, _, _| (), paint).absolute().inset_0())
        .child(
            div()
                .absolute()
                .top(px(TOGGLE_KNOB_INSET))
                .left(px(knob))
                .size(px(TOGGLE_KNOB))
                .rounded_full()
                .bg(p.text_strong),
        )
}

pub fn wake(
    from: f32,
    at: f32,
    extent: f32,
    age: f64,
    spectrum: Spectrum,
    surface: &Surface,
) -> Option<impl IntoElement + use<>> {
    if !(0.0..WAKE_TIME).contains(&age) {
        return None;
    }
    let surface = surface.clone();
    let fade = (1.0 - (age / WAKE_TIME) as f32).powf(1.5);
    let paint = move |bounds: Bounds<Pixels>, (), window: &mut Window, _: &mut gpui::App| {
        let width = f32::from(bounds.size.width);
        let (low, high) = (from.min(at), from.max(at) + extent);
        dither::halftone(&surface, bounds, PITCH, NO_BLOOM, window, |c| {
            let x = c.u() * width;
            if x < low || x > high || (x >= at && x <= at + extent) {
                return None;
            }
            let near = 1.0 - ((x - at - extent / 2.0).abs() / (high - low)).min(1.0);
            let level = WAKE_PEAK * fade * near.powi(2) + 0.3 * shiver(c, age);
            dither::on(level, c.x, c.y).then(|| flat(spectrum.color(1.0 - near, 0.0, 1.0)))
        });
    };
    Some(canvas(|_, _, _| (), paint).absolute().inset_0())
}

pub fn pointer_light(
    pointer: Option<Point<Pixels>>,
    now: f64,
    spectrum: Spectrum,
    surface: &Surface,
) -> impl IntoElement + use<> {
    let surface = surface.clone();
    let paint = move |bounds: Bounds<Pixels>, (), window: &mut Window, _: &mut gpui::App| {
        let (width, height) = (f32::from(bounds.size.width), f32::from(bounds.size.height));
        let at = pointer.filter(|at| bounds.contains(at)).map(|at| {
            (
                f32::from(at.x - bounds.origin.x),
                f32::from(at.y - bounds.origin.y),
            )
        });
        dither::halftone(&surface, bounds, PITCH, NO_BLOOM, window, |c| {
            let (ox, oy) = at?;
            let distance = (c.u() * width - ox).hypot(c.v() * height - oy) / LIGHT_REACH;
            if distance > 1.0 {
                return None;
            }
            let level = (LIGHT_PEAK + 0.5 * shiver(c, now)) * (1.0 - distance).powi(2);
            dither::on(level, c.x, c.y).then(|| flat(spectrum.color(distance, 0.0, 1.0)))
        });
    };
    canvas(|_, _, _| (), paint).absolute().inset_0()
}
