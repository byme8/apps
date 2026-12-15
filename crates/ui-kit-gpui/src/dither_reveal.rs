use std::f32::consts::TAU;

use gpui::{Bounds, IntoElement, Pixels, Rgba, Styled, Window, canvas};

use crate::dither::{self, Cell, Dot, Surface};
use crate::dither_wave::{Spectrum, shiver};

pub const RESOLVE_TIME: f64 = 0.9;
const PITCH: f32 = 2.0;
const NO_BLOOM: (usize, f32) = (0, 0.0);
const FRONT_SOFT: f32 = 0.45;
const FRONT_EDGE: f32 = 0.1;
const SHIMMER_SPAN: f32 = 260.0;
const SHIMMER_RATE: f32 = 0.55;
const SHIMMER_REST: f32 = 0.2;
const SHIMMER_PEAK: f32 = 0.45;

#[derive(Clone, Copy, Debug)]
pub struct Bar {
    pub left: f32,
    pub top: f32,
    pub width: f32,
    pub height: f32,
}

fn flat(color: Rgba) -> Dot {
    Dot {
        size: 1.0,
        color,
        split: 0.0,
        round: false,
    }
}

fn behind(hidden: f32, c: Cell) -> f32 {
    (1.0 - hidden) * (1.0 + FRONT_SOFT) - (0.75 * c.u() + 0.25 * (1.0 - c.v()))
}

pub fn cover(
    hidden: f32,
    fill: Rgba,
    edge: Spectrum,
    surface: &Surface,
) -> Option<impl IntoElement + use<>> {
    if hidden <= 0.0 {
        return None;
    }
    let surface = surface.clone();
    let paint = move |bounds: Bounds<Pixels>, (), window: &mut Window, _: &mut gpui::App| {
        dither::halftone(&surface, bounds, PITCH, NO_BLOOM, window, |c| {
            let behind = behind(hidden, c);
            if dither::on(1.0 - behind / FRONT_SOFT, c.x, c.y) {
                Some(flat(fill))
            } else {
                (behind < FRONT_EDGE).then(|| flat(edge.color(behind, 0.0, 1.0)))
            }
        });
    };
    Some(canvas(|_, _, _| (), paint).absolute().inset_0())
}

pub fn skeleton(
    hidden: f32,
    now: f64,
    bars: &'static [Bar],
    spectrum: Spectrum,
    surface: &Surface,
) -> Option<impl IntoElement + use<>> {
    if hidden <= 0.0 {
        return None;
    }
    let surface = surface.clone();
    let paint = move |bounds: Bounds<Pixels>, (), window: &mut Window, _: &mut gpui::App| {
        let (width, height) = (f32::from(bounds.size.width), f32::from(bounds.size.height));
        dither::halftone(&surface, bounds, PITCH, NO_BLOOM, window, |c| {
            let (x, y) = (c.u() * width, c.v() * height);
            let bar = bars
                .iter()
                .any(|b| x >= b.left && x < b.left + b.width && y >= b.top && y < b.top + b.height);
            if !bar || behind(hidden, c) > 0.0 {
                return None;
            }
            let swell = 0.5 + 0.5 * (TAU * (x / SHIMMER_SPAN - now as f32 * SHIMMER_RATE)).sin();
            let level = SHIMMER_REST + SHIMMER_PEAK * swell.powi(3) + 0.6 * shiver(c, now);
            dither::on(level, c.x, c.y).then(|| flat(spectrum.color(swell, 0.0, 1.0)))
        });
    };
    Some(canvas(|_, _, _| (), paint).absolute().inset_0())
}
