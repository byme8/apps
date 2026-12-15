use gpui::{BorderStyle, Bounds, Hsla, Pixels, Point, Rgba, Window, point, px, quad, size};
use ui_kit_gpui::dither::{self, Cell, Surface};
use ui_kit_gpui::motion::ease;
use ui_kit_gpui::theme::{Palette, hex, lerp, radius};

#[derive(Clone, Copy, PartialEq)]
pub enum Kind {
    Resolve,
    Terrain,
    Shadow,
    Focus,
    Graph,
    Trail,
}

#[derive(Clone, Copy)]
pub struct Frame {
    pub t: f64,
    pub cell: f32,
    pub pointer: Option<Point<Pixels>>,
    pub p: Palette,
    pub dark: bool,
}

struct Scene {
    t: f32,
    aspect: f32,
    pointer: Option<(f32, f32)>,
    p: Palette,
    dark: bool,
}

fn pulse(t: f32, period: f32) -> f32 {
    let phase = f64::from((t / period).fract());
    ease(phase, 0.3) * (1.0 - ease(phase - 0.6, 0.25))
}

const CARDS: [(f32, f32, f32, f32, f32); 3] = [
    (0.42, 0.40, 0.94, 0.90, 0.15),
    (0.24, 0.24, 0.78, 0.76, 0.5),
    (0.08, 0.10, 0.62, 0.62, 0.85),
];

fn resolve(s: &Scene, c: Cell) -> Option<Rgba> {
    let progress = s.pointer.map_or(pulse(s.t, 5.0), |(u, _)| u);
    let colors = [s.p.text_strong, s.p.accent, s.p.text_dim];
    let (u, v) = (c.u(), c.v());
    CARDS
        .iter()
        .zip(colors)
        .find_map(|(&(left, top, right, bottom, depth), color)| {
            let inside = u >= left && u < right && v >= top && v < bottom;
            let coverage = ((progress * 1.5 - depth * 0.9) / 0.45).clamp(0.0, 1.0);
            (inside && dither::on(coverage, c.x, c.y)).then_some(color)
        })
}

fn terrain(s: &Scene, c: Cell) -> Option<Rgba> {
    let (x, y, t) = (c.u() * s.aspect, c.v(), s.t);
    let mut height = 0.5
        + 0.25 * (x * 5.0 + t * 0.7).sin() * (y * 4.0 - t * 0.5).cos()
        + 0.25 * ((x + y) * 3.3 - t * 0.9 + (y * 6.0 + t * 0.3).sin()).sin();
    if let Some((u, v)) = s.pointer {
        let (dx, dy) = (x - u * s.aspect, y - v);
        height += 0.45 * (-(dx * dx + dy * dy) / 0.02).exp();
    }
    let p = &s.p;
    Some(dither::ramp(
        &[
            p.canvas,
            p.line,
            p.line_strong,
            p.text_dim,
            p.accent,
            p.text_strong,
        ],
        height,
        c.x,
        c.y,
    ))
}

fn lift(s: &Scene) -> f32 {
    s.pointer
        .map_or(0.5 + 0.5 * (s.t * 1.1).sin(), |(_, v)| 1.0 - v)
}

fn card(s: &Scene, drop: f32) -> (f32, f32, f32, f32) {
    (s.aspect / 2.0, 0.45 + drop, s.aspect * 0.3, 0.2)
}

fn shadow(s: &Scene, c: Cell) -> Option<Rgba> {
    let e = lift(s);
    let (cx, cy, hw, hh) = card(s, e * 0.09);
    let (qx, qy) = ((c.u() * s.aspect - cx).abs() - hw, (c.v() - cy).abs() - hh);
    let distance = qx.max(0.0).hypot(qy.max(0.0)) + qx.max(qy).min(0.0);
    let spread = 0.03 + e * 0.2;
    let density = (1.0 - distance / spread).clamp(0.0, 1.0).powi(2) * (0.9 - 0.4 * e);
    let core = if s.dark {
        hex(0x000000)
    } else {
        lerp(s.p.canvas, s.p.text_strong, 0.55)
    };
    let rim = lerp(core, s.p.accent, 0.6);
    dither::on(density, c.x, c.y).then_some(if density > 0.45 { core } else { rim })
}

fn paint_card(s: &Scene, bounds: Bounds<Pixels>, window: &mut Window) {
    let (cx, cy, hw, hh) = card(s, -lift(s) * 0.04);
    let (w, h) = (f32::from(bounds.size.width), f32::from(bounds.size.height));
    let origin = point(
        bounds.origin.x + px((cx - hw) / s.aspect * w),
        bounds.origin.y + px((cy - hh) * h),
    );
    let extent = size(px(2.0 * hw / s.aspect * w), px(2.0 * hh * h));
    window.paint_quad(quad(
        Bounds::new(origin, extent),
        px(radius::CARD),
        s.p.raised,
        px(1.0),
        Hsla::from(s.p.line_strong),
        BorderStyle::default(),
    ));
}

fn depth_color(p: &Palette, depth: f32) -> Rgba {
    if depth < 0.5 {
        lerp(p.text_strong, p.accent, depth * 2.0)
    } else {
        lerp(p.accent, p.text_dim, (depth - 0.5) * 2.0)
    }
}

fn focus(s: &Scene, c: Cell) -> Option<Rgba> {
    let plane = s.pointer.map_or(0.5 + 0.5 * (s.t * 0.7).sin(), |(u, _)| u);
    (0..5).find_map(|i| {
        let depth = i as f32 / 4.0;
        let blur = (depth - plane).abs();
        let q = c.coarse(1 + (blur * 5.0).round() as i32);
        let (dx, dy) = (
            q.u() * s.aspect - s.aspect * (0.18 + 0.16 * i as f32),
            q.v() - 0.5 - 0.16 * (i as f32 * 2.1).sin(),
        );
        let inside = dx.hypot(dy) < 0.2;
        (inside && dither::on(1.0 - blur * 0.8, q.x, q.y)).then(|| depth_color(&s.p, depth))
    })
}

fn graph(s: &Scene, c: Cell) -> Option<Rgba> {
    let (x, v, t) = (c.u() * s.aspect, c.v(), s.t);
    let value = 0.45
        + 0.18 * (x * 4.0 + t * 0.8).sin()
        + 0.1 * (x * 9.3 - t * 1.3).sin()
        + 0.05 * (x * 21.0 + t * 2.0).sin();
    let line = 1.0 - value;
    if (v - line).abs() <= 1.0 / c.rows as f32 {
        return Some(s.p.accent);
    }
    if v < line {
        return None;
    }
    let depth = (v - line) / (1.0 - line);
    let deep = lerp(s.p.accent, s.p.canvas, 0.6);
    dither::on((1.0 - depth).powf(1.5) * 0.8, c.x, c.y)
        .then(|| dither::ramp(&[s.p.accent, deep], depth, c.x + 3, c.y + 5))
}

const ROWS: f32 = 6.0;
const STEP: f32 = 1.4;
const MOVE: f64 = 0.4;
const LAG: f32 = 0.25;

fn bar(t: f32) -> f32 {
    let n = (t / STEP).floor();
    let row = |n: f32| (n as i64 * 5 + n as i64 / 2).rem_euclid(ROWS as i64) as f32;
    let (from, to) = (row(n - 1.0), row(n));
    from + (to - from) * ease(f64::from(t - n * STEP), MOVE)
}

fn trail(s: &Scene, c: Cell) -> Option<Rgba> {
    let (u, y) = (c.u(), c.v() * ROWS);
    let (now, before) = (bar(s.t), bar(s.t - LAG));
    let row = y.floor();
    let length = 0.3 + 0.1 * ((row as i32 * 7) % 5) as f32;
    if (0.4..0.6).contains(&y.fract()) && (0.06..0.06 + length).contains(&u) {
        return Some(if (row - now).abs() < 0.5 {
            s.p.text_strong
        } else {
            s.p.text_dim
        });
    }
    if !(0.02..0.98).contains(&u) {
        return None;
    }
    if y >= now && y < now + 1.0 {
        return Some(s.p.select);
    }
    let span = (now - before).abs();
    let distance = if y < now { now - y } else { y - now - 1.0 };
    if span <= 0.0 || y < now.min(before) || y >= now.max(before) + 1.0 {
        return None;
    }
    let far = (distance / span).clamp(0.0, 1.0);
    dither::on((1.0 - far) * 0.9, c.x, c.y).then(|| lerp(s.p.select, s.p.accent, far * 0.7))
}

pub fn paint(
    kind: Kind,
    surface: &Surface,
    bounds: Bounds<Pixels>,
    frame: &Frame,
    window: &mut Window,
) {
    let (w, h) = (f32::from(bounds.size.width), f32::from(bounds.size.height));
    let scene = Scene {
        t: frame.t as f32,
        aspect: w / h,
        pointer: frame.pointer.filter(|at| bounds.contains(at)).map(|at| {
            (
                f32::from(at.x - bounds.origin.x) / w,
                f32::from(at.y - bounds.origin.y) / h,
            )
        }),
        p: frame.p,
        dark: frame.dark,
    };
    dither::paint(surface, bounds, frame.cell, window, |c| match kind {
        Kind::Resolve => resolve(&scene, c),
        Kind::Terrain => terrain(&scene, c),
        Kind::Shadow => shadow(&scene, c),
        Kind::Focus => focus(&scene, c),
        Kind::Graph => graph(&scene, c),
        Kind::Trail => trail(&scene, c),
    });
    if kind == Kind::Shadow {
        paint_card(&scene, bounds, window);
    }
}
