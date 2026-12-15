use gpui::{Bounds, IntoElement, Pixels, Point, Rgba, Styled, Window, canvas, hsla};

use crate::dither::{self, Cell, Dot, Surface};
use crate::motion::ease;
use crate::theme::{self, ModeKind, radius};

#[derive(Clone, Copy, Debug)]
pub struct Spectrum {
    pub hue: f32,
    pub spread: f32,
    pub saturation: f32,
    pub light: Option<f32>,
}

impl Spectrum {
    pub fn rainbow(hue: f32) -> Spectrum {
        Spectrum {
            hue,
            spread: 0.9,
            saturation: 0.9,
            light: None,
        }
    }

    pub fn tone(color: Rgba) -> Spectrum {
        let hsla = gpui::Hsla::from(color);
        Spectrum {
            hue: hsla.h,
            spread: 0.14,
            saturation: hsla.s.max(0.6),
            light: None,
        }
    }

    pub fn ink(color: Rgba) -> Spectrum {
        let hsla = gpui::Hsla::from(color);
        Spectrum {
            hue: hsla.h,
            spread: 0.0,
            saturation: hsla.s,
            light: Some(hsla.l),
        }
    }

    pub fn color(&self, behind: f32, heat: f32, alpha: f32) -> Rgba {
        let hue = (self.hue + behind * self.spread).rem_euclid(1.0);
        let light = self.light.unwrap_or_else(|| {
            let base = if theme::mode() == ModeKind::Dark {
                0.6
            } else {
                0.5
            };
            base + 0.3 * heat.clamp(0.0, 1.0)
        });
        hsla(hue, self.saturation, light, alpha).into()
    }
}

pub fn shiver(c: Cell, now: f64) -> f32 {
    let seed = (c.x.wrapping_mul(73_856_093) ^ c.y.wrapping_mul(19_349_663)) as u32 % 1024;
    SHIVER * (now as f32 * SHIVER_RATE + seed as f32 * 0.37).sin()
}

const SHIVER: f32 = 0.09;
const SHIVER_RATE: f32 = 11.0;

#[derive(Clone, Copy, Debug)]
pub struct Profile {
    pub lead: f32,
    pub tail: f32,
    pub peak: f32,
    pub hot: f32,
}

impl Profile {
    pub const WAVE: Profile = Profile {
        lead: 0.08,
        tail: 0.6,
        peak: 0.85,
        hot: 0.22,
    };

    pub fn level(&self, behind: f32, stretch: f32) -> f32 {
        if behind <= 0.0 {
            return 0.0;
        }
        let lead = (behind / self.lead).min(1.0);
        let tail = (1.0 - behind / (self.tail * stretch)).max(0.0).powf(1.5);
        self.peak * lead * tail * (0.85 + 0.15 * (behind * 26.0).sin())
    }

    pub fn heat(&self, behind: f32) -> f32 {
        (1.0 - behind / self.hot).max(0.0)
    }
}

#[derive(Clone, Copy, Debug)]
pub struct Shape {
    pub duration: f64,
    pub ready: f64,
    pub origin: (f32, f32),
    pub pitch: f32,
    pub corner: f32,
    pub rim_cells: f32,
    pub rim_linger: f32,
    pub bloom: (usize, f32),
    pub profile: Profile,
}

impl Shape {
    pub const CARD: Shape = Shape {
        duration: 3.4,
        ready: 1.5,
        origin: (0.5, 0.88),
        pitch: 3.0,
        corner: 16.0,
        rim_cells: 9.0,
        rim_linger: 1.2,
        bloom: (2, 1.5),
        profile: Profile::WAVE,
    };

    pub const CONTROL: Shape = Shape {
        duration: 1.5,
        ready: 0.3,
        origin: (0.5, 0.5),
        pitch: 2.0,
        corner: radius::BUTTON,
        rim_cells: 2.0,
        rim_linger: 0.8,
        bloom: (1, 1.4),
        profile: Profile::WAVE,
    };

    pub(crate) fn inside(&self, c: Cell) -> Option<(i32, i32)> {
        let corner = (self.corner / self.pitch).ceil() as i32;
        let (near_x, near_y) = (c.x.min(c.columns - 1 - c.x), c.y.min(c.rows - 1 - c.y));
        let cut = near_x < corner
            && near_y < corner
            && ((corner - near_x) as f32).hypot((corner - near_y) as f32) > corner as f32 + 0.5;
        (!cut).then_some((near_x, near_y))
    }

    fn travel(&self) -> f32 {
        1.08 + self.profile.tail * (1.0 + self.rim_linger)
    }
}

#[derive(Clone, Copy, Debug)]
pub struct Wave {
    starts: [f64; 3],
}

impl Default for Wave {
    fn default() -> Self {
        Wave {
            starts: [f64::NEG_INFINITY; 3],
        }
    }
}

impl Wave {
    pub fn play(&mut self, at: f64, now: f64, shape: &Shape) -> bool {
        let ready = now - self.starts[0] >= shape.ready;
        if ready {
            self.starts = [at, self.starts[0], self.starts[1]];
        }
        ready
    }

    pub fn age(&self, now: f64) -> f64 {
        now - self.starts[0]
    }

    pub fn active(&self, now: f64, shape: &Shape) -> bool {
        self.starts
            .iter()
            .any(|started| (0.0..shape.duration).contains(&(now - started)))
    }

    pub fn layer(
        &self,
        now: f64,
        shape: Shape,
        spectrum: Spectrum,
        surface: &Surface,
    ) -> Option<impl IntoElement + use<>> {
        if !self.active(now, &shape) {
            return None;
        }
        let ages = self.starts.map(|started| now - started);
        let surface = surface.clone();
        let paint = move |bounds: Bounds<Pixels>, (), window: &mut Window, _: &mut gpui::App| {
            let extent = (f32::from(bounds.size.width), f32::from(bounds.size.height));
            dither::halftone(&surface, bounds, shape.pitch, shape.bloom, window, |c| {
                dot(ages, &shape, &spectrum, extent, c)
            });
        };
        Some(canvas(|_, _, _| (), paint).absolute().inset_0())
    }
}

const RIPPLE: Profile = Profile {
    lead: 0.1,
    tail: 0.5,
    peak: 0.45,
    hot: 0.2,
};
const RIPPLE_TIME: f64 = 0.55;
const RIPPLE_REACH: f32 = 90.0;
const RIPPLE_PITCH: f32 = 2.0;

#[derive(Clone, Copy, Debug, Default)]
pub struct Ripple {
    started: Option<(f64, Point<Pixels>)>,
}

impl Ripple {
    pub fn play(&mut self, at: Point<Pixels>, now: f64) {
        self.started = Some((now, at));
    }

    pub fn layer(
        &self,
        now: f64,
        corner: f32,
        spectrum: Spectrum,
        surface: &Surface,
    ) -> Option<impl IntoElement + use<>> {
        let (start, at) = self.started?;
        let age = now - start;
        if !(0.0..RIPPLE_TIME).contains(&age) {
            return None;
        }
        let surface = surface.clone();
        let shape = Shape {
            corner,
            pitch: RIPPLE_PITCH,
            ..Shape::CONTROL
        };
        let paint = move |bounds: Bounds<Pixels>, (), window: &mut Window, _: &mut gpui::App| {
            let (width, height) = (f32::from(bounds.size.width), f32::from(bounds.size.height));
            let (ox, oy) = (
                f32::from(at.x - bounds.origin.x),
                f32::from(at.y - bounds.origin.y),
            );
            let fade = 1.0 - (age / RIPPLE_TIME) as f32;
            dither::halftone(&surface, bounds, RIPPLE_PITCH, (0, 0.0), window, |c| {
                shape.inside(c)?;
                let distance = (c.u() * width - ox).hypot(c.v() * height - oy) / RIPPLE_REACH;
                let behind = ease(age, RIPPLE_TIME) - distance;
                let level = RIPPLE.level(behind, 1.0) * fade * (1.0 - distance).max(0.0);
                dither::on(level, c.x, c.y).then(|| Dot {
                    size: 1.0,
                    color: spectrum.color(behind, 0.0, 1.0),
                    split: 0.0,
                    round: false,
                })
            });
        };
        Some(canvas(|_, _, _| (), paint).absolute().inset_0())
    }
}

fn dot(
    ages: [f64; 3],
    shape: &Shape,
    spectrum: &Spectrum,
    (width, height): (f32, f32),
    c: Cell,
) -> Option<Dot> {
    let (near_x, near_y) = shape.inside(c)?;
    let (ox, oy) = (shape.origin.0 * width, shape.origin.1 * height);
    let far = ox.max(width - ox).hypot(oy.max(height - oy));
    let distance = (c.u() * width - ox).hypot(c.v() * height - oy) / far;
    let rim = (1.0 - near_x.min(near_y) as f32 / shape.rim_cells)
        .max(0.0)
        .powi(2);
    let (level, behind) = ages
        .into_iter()
        .filter(|age| (0.0..shape.duration).contains(age))
        .map(|age| {
            let front = shape.travel() * (1.0 - (1.0 - (age / shape.duration) as f32).powf(1.6));
            (
                shape
                    .profile
                    .level(front - distance, 1.0 + shape.rim_linger * rim),
                front - distance,
            )
        })
        .max_by(|a, b| a.0.total_cmp(&b.0))?;
    if !dither::on(level, c.x, c.y) {
        return None;
    }
    Some(Dot {
        size: 1.0,
        color: spectrum.color(behind, shape.profile.heat(behind), 0.6 + 0.4 * level),
        split: 0.25 * (1.0 - ease(ages[0] - 0.18 * shape.duration, 0.41 * shape.duration)),
        round: false,
    })
}
