use std::f32::consts::TAU;

use gpui::{Bounds, Div, IntoElement, ParentElement, Pixels, Styled, Window, canvas, div, px};

use crate::dither::{self, Cell, Dot, Surface};
use crate::dither_wave::{Profile, Shape, Spectrum, shiver};
use crate::theme::{palette, radius};

pub const PROGRESS_HEIGHT: f32 = 10.0;
pub const BUSY_SIZE: f32 = 24.0;
const PITCH: f32 = 2.0;
const BLOOM: (usize, f32) = (1, 1.4);
const FILL: Profile = Profile {
    lead: 0.012,
    tail: 1.0,
    peak: 1.0,
    hot: 0.1,
};
const FILL_FLOOR: f32 = 0.5;
const BAR_WAVES: f32 = 1.5;
const BAR_RATE: f32 = 0.7;
const NO_BLOOM: (usize, f32) = (0, 0.0);

fn track(surface: &Surface, shade: impl Fn(Cell) -> Option<Dot> + 'static) -> Div {
    let surface = surface.clone();
    let paint = move |bounds: Bounds<Pixels>, (), window: &mut Window, _: &mut gpui::App| {
        dither::halftone(&surface, bounds, PITCH, BLOOM, window, &shade);
    };
    div()
        .relative()
        .w_full()
        .h(px(PROGRESS_HEIGHT))
        .rounded(px(radius::METER))
        .bg(palette().raised)
        .child(canvas(|_, _, _| (), paint).absolute().inset_0())
}

fn lit(level: f32, behind: f32, profile: &Profile, spectrum: &Spectrum, c: Cell) -> Option<Dot> {
    dither::on(level, c.x, c.y).then(|| Dot {
        size: 1.0,
        color: spectrum.color(behind, profile.heat(behind), 0.6 + 0.4 * level),
        split: 0.0,
        round: false,
    })
}

pub fn progress(frac: f32, now: f64, spectrum: Spectrum, surface: &Surface) -> Div {
    let frac = frac.clamp(0.0, 1.0);
    track(surface, move |c| {
        let behind = frac - c.u();
        let swell = 0.12 * (behind * 40.0 - now as f32 * 5.0).sin();
        let level = FILL.level(behind, 1.0).max(if behind > 0.0 {
            FILL_FLOOR + swell
        } else {
            0.0
        });
        lit(level, behind, &FILL, &spectrum, c)
    })
}

const STREAK: Profile = Profile {
    lead: 0.03,
    tail: 0.4,
    peak: 1.0,
    hot: 0.1,
};
const STREAK_RATE: f32 = 0.45;
const WORKING_RIM: f32 = 3.0;
const WORKING_REST: f32 = 0.22;
const WORKING_INSIDE: f32 = 0.05;

pub fn working_layer(
    now: f64,
    shape: Shape,
    spectrum: Spectrum,
    surface: &Surface,
) -> impl IntoElement + use<> {
    let surface = surface.clone();
    let paint = move |bounds: Bounds<Pixels>, (), window: &mut Window, _: &mut gpui::App| {
        let (width, height) = (f32::from(bounds.size.width), f32::from(bounds.size.height));
        dither::halftone(&surface, bounds, shape.pitch, shape.bloom, window, |c| {
            let (near_x, near_y) = shape.inside(c)?;
            let (x, y) = (c.u() * width, c.v() * height);
            let walked = if near_y <= near_x {
                if c.v() < 0.5 {
                    x
                } else {
                    2.0 * width + height - x
                }
            } else if c.u() >= 0.5 {
                width + y
            } else {
                2.0 * (width + height) - y
            };
            let rim = (1.0 - near_x.min(near_y) as f32 / WORKING_RIM).max(0.0);
            let behind =
                (now as f32 * STREAK_RATE - walked / (2.0 * (width + height))).rem_euclid(0.5);
            let level =
                rim * (WORKING_REST + STREAK.level(behind, 1.0)) + WORKING_INSIDE + shiver(c, now);
            dither::on(level, c.x, c.y).then(|| Dot {
                size: 1.0,
                color: spectrum.color(
                    behind,
                    STREAK.heat(behind) * rim,
                    0.55 + 0.45 * level.min(1.0),
                ),
                split: 0.0,
                round: false,
            })
        });
    };
    canvas(|_, _, _| (), paint).absolute().inset_0()
}

fn flowing(phase: f32, spectrum: &Spectrum, now: f64, c: Cell) -> Option<Dot> {
    let swell = 0.5 + 0.5 * (TAU * phase).sin();
    let level = 0.12 + 0.8 * swell.powi(2) + shiver(c, now);
    dither::on(level, c.x, c.y).then(|| Dot {
        size: 1.0,
        color: spectrum.color(
            swell,
            (swell - 0.6) * 2.5,
            0.55 + 0.45 * level.clamp(0.0, 1.0),
        ),
        split: 0.0,
        round: false,
    })
}

pub fn busy_bar(now: f64, spectrum: Spectrum, surface: &Surface) -> Div {
    track(surface, move |c| {
        let drift = 0.08 * (TAU * (c.u() * 3.7 + now as f32 * 0.31)).sin();
        flowing(
            c.u() * BAR_WAVES - now as f32 * BAR_RATE + drift,
            &spectrum,
            now,
            c,
        )
    })
}

const PULSE: Profile = Profile {
    lead: 0.14,
    tail: 0.6,
    peak: 0.9,
    hot: 0.2,
};
const PULSE_RATE: f64 = 0.8;
const PULSE_TRAVEL: f32 = 1.6;

pub fn busy(
    now: f64,
    size: f32,
    spectrum: Spectrum,
    surface: &Surface,
) -> impl IntoElement + use<> {
    let surface = surface.clone();
    let paint = move |bounds: Bounds<Pixels>, (), window: &mut Window, _: &mut gpui::App| {
        dither::halftone(&surface, bounds, PITCH, NO_BLOOM, window, |c| {
            let distance = (c.u() - 0.5).hypot(c.v() - 0.5) * 2.0;
            if distance > 1.0 {
                return None;
            }
            let (level, behind) = [0.0, 0.5]
                .map(|offset| {
                    let phase = (now * PULSE_RATE + offset).fract() as f32;
                    let behind = phase * PULSE_TRAVEL - distance;
                    (PULSE.level(behind, 1.0) * (1.0 - distance.powi(2)), behind)
                })
                .into_iter()
                .max_by(|a, b| a.0.total_cmp(&b.0))?;
            dither::on(level + 0.5 * shiver(c, now), c.x, c.y).then(|| Dot {
                size: 1.0,
                color: spectrum.color(behind, 0.0, 1.0),
                split: 0.0,
                round: false,
            })
        });
    };
    canvas(|_, _, _| (), paint).size(px(size)).flex_none()
}
