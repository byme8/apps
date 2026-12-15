use gpui::{ScrollEvent, px};

use crate::app::App;
use crate::edit;
use crate::ui_wave::HEADER;

pub const BAR: f32 = 14.0;
pub const RULER: f32 = 22.0;
const SNAP_PX: f64 = 8.0;
const MIN_THUMB: f32 = 24.0;
const KEY_PAN: f64 = 0.1;
const END_SHOWN: f64 = 0.9;
const LINE_PX: f32 = 50.0;
const ZOOM_PX: f64 = 200.0;

pub enum Pan {
    Left,
    Right,
    Home,
    End,
}

fn extent(app: &App, visible: f64) -> f64 {
    (app.project.end() * 1.1).max(visible)
}

pub fn wave_left(app: &App) -> f32 {
    f32::from(app.ui.area.get().origin.x) + HEADER
}

pub fn wave_width(app: &App, fallback: f32) -> f64 {
    let width = f32::from(app.ui.area.get().size.width);
    let width = if width > 0.0 { width } else { fallback };
    (width - HEADER).max(1.0) as f64
}

pub fn t_at(app: &App, x: f32) -> f64 {
    (app.view.start + (x - wave_left(app)) as f64 * app.view.per_px).max(0.0)
}

pub struct Thumb {
    pub x: f32,
    pub width: f32,
    pub travel: f32,
    pub max_start: f64,
}

pub fn thumb(app: &App) -> Thumb {
    let w = wave_width(app, 0.0) as f32;
    let visible = w as f64 * app.view.per_px;
    let total = extent(app, visible);
    let width = ((visible / total) as f32 * w).clamp(MIN_THUMB.min(w), w);
    let travel = (w - width).max(1.0);
    let max_start = (total - visible).max(0.0);
    let x = (app.view.start / max_start.max(1e-9)) as f32 * travel;
    Thumb {
        x,
        width,
        travel,
        max_start,
    }
}

pub fn clamp_view(app: &mut App) {
    let max_start = thumb(app).max_start;
    app.view.start = app.view.start.clamp(0.0, max_start);
}

pub fn pan(app: &mut App, by_px: f64) {
    if by_px != 0.0 {
        app.view.start -= by_px * app.view.per_px;
        app.view.fit = false;
    }
}

impl App {
    pub fn pan_key(&mut self, key: Pan) {
        let width = wave_width(self, 0.0);
        match key {
            Pan::Left => pan(self, width * KEY_PAN),
            Pan::Right => pan(self, -width * KEY_PAN),
            Pan::Home => {
                self.view.start = 0.0;
                self.view.fit = false;
            }
            Pan::End => {
                self.view.start = self.project.end() - width * self.view.per_px * END_SHOWN;
                self.view.fit = false;
            }
        }
        clamp_view(self);
    }
}

pub fn wheel(app: &mut App, e: &ScrollEvent) -> bool {
    let area = app.ui.area.get();
    let (x, y) = (f32::from(e.position.x), f32::from(e.position.y));
    let (left, top) = (f32::from(area.origin.x), f32::from(area.origin.y));
    let (right, bottom) = (
        left + f32::from(area.size.width),
        top + f32::from(area.size.height),
    );
    if !(left..right).contains(&x) || !(top..bottom).contains(&y) {
        return false;
    }
    let in_wave = x >= left + HEADER;
    let over_lanes = (top + RULER..bottom - BAR).contains(&y);
    let over_axis = (y < top + RULER && in_wave) || y >= bottom - BAR;
    if !over_lanes && !over_axis {
        return false;
    }
    let d = e.delta.pixel_delta(px(LINE_PX));
    let (dx, dy) = (f32::from(d.x) as f64, f32::from(d.y) as f64);
    if e.modifiers.control {
        let zoom = (dy / ZOOM_PX).exp();
        let at = (x - wave_left(app)).clamp(0.0, wave_width(app, 0.0) as f32) as f64;
        let anchor = app.view.start + at * app.view.per_px;
        app.view.per_px = (app.view.per_px / zoom).clamp(1e-5, 60.0);
        app.view.start = anchor - at * app.view.per_px;
        app.view.fit = false;
    } else {
        pan(app, dx);
        if over_axis {
            pan(app, dy);
        } else {
            app.ui.scroll_y -= dy as f32;
        }
    }
    clamp_view(app);
    true
}

pub fn snap_points(app: &App, skip: Option<u64>) -> Vec<f64> {
    let mut points = vec![0.0, app.cursor];
    for t in app.project.tracks.iter().filter(|t| Some(t.id) != skip) {
        points.push(t.offset);
        points.push(t.end());
        let rate = t.rate.max(1) as f64;
        points.extend(
            edit::boundaries(&t.keep())
                .into_iter()
                .map(|b| t.offset + b as f64 / rate),
        );
    }
    points
}

pub fn snap_to(app: &App, alt: bool, t: f64, points: &[f64]) -> Option<f64> {
    if !app.snap || alt {
        return None;
    }
    let reach = SNAP_PX * app.view.per_px;
    points
        .iter()
        .copied()
        .filter(|p| (p - t).abs() <= reach)
        .min_by(|a, b| (a - t).abs().total_cmp(&(b - t).abs()))
}

pub fn snap(app: &mut App, alt: bool, t: f64, points: &[f64]) -> f64 {
    match snap_to(app, alt, t, points) {
        Some(p) => {
            app.snap_guide = Some(p);
            p
        }
        None => t,
    }
}
