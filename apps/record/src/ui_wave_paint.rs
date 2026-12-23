use std::sync::Arc;

use gpui::{Bounds, Pixels, Rgba, Window, fill, point, px, size};
use ui_kit_gpui::theme::radius;

use crate::app::Loaded;
use crate::audio::PEAK_BUCKET;
use crate::edit::{self, Span};
use crate::project::Track;
use crate::theme;
use crate::ui_lane::STRIP;

pub struct Paint {
    pub track: Track,
    pub loaded: Option<Arc<Loaded>>,
    pub start: f64,
    pub per_px: f64,
    pub selected: bool,
    pub selection: Option<(f64, f64)>,
    pub cursor: f64,
    pub play: Option<f64>,
    pub color: Rgba,
}

fn quad(window: &mut Window, x: f32, top: Pixels, width: f32, height: Pixels, color: Rgba) {
    window.paint_quad(fill(
        Bounds::new(point(px(x), top), size(px(width), height)),
        color,
    ));
}

pub fn paint_lane(p: &Paint, area: Bounds<Pixels>, window: &mut Window) {
    let left = f32::from(area.origin.x);
    let right = left + f32::from(area.size.width);
    let x_of = |t: f64| left + ((t - p.start) / p.per_px) as f32;
    let track = &p.track;
    let bx0 = x_of(track.offset).max(left);
    let bx1 = x_of(track.end()).min(right);
    let pal = theme::palette();
    if bx1 > bx0 {
        let body = Bounds::new(
            point(px(bx0), area.origin.y),
            size(px(bx1 - bx0), area.size.height),
        );
        let strip = Bounds::new(body.origin, size(body.size.width, px(STRIP)));
        let fill_color = if p.selected {
            pal.raised_hover
        } else {
            pal.raised
        };
        window.paint_quad(fill(body, fill_color).corner_radii(px(radius::ROW)));
        window.paint_quad(fill(strip, pal.select).corner_radii(px(radius::ROW)));
        let wave = Bounds::new(
            point(body.origin.x, body.origin.y + px(STRIP)),
            size(body.size.width, body.size.height - px(STRIP)),
        );
        if let Some(loaded) = &p.loaded {
            draw_wave(window, wave, p, loaded, left);
        }
        let rate = track.rate.max(1) as f64;
        for b in edit::boundaries(&track.keep()) {
            let x = x_of(track.offset + b as f64 / rate);
            if (bx0..bx1).contains(&x) {
                quad(
                    window,
                    x - 0.5,
                    wave.origin.y,
                    1.0,
                    wave.size.height,
                    pal.text_dim,
                );
            }
        }
    }
    if p.selected
        && let Some((a, b)) = p.selection
    {
        let (sa, sb) = (x_of(a).max(left), x_of(b).min(right));
        if sb > sa {
            quad(
                window,
                sa,
                area.origin.y,
                sb - sa,
                area.size.height,
                theme::tint(pal.accent, theme::selection_alpha()),
            );
        }
    }
    marker(window, area, x_of(p.cursor), pal.text, 1.0);
    if let Some(at) = p.play {
        marker(window, area, x_of(at), pal.success, 2.0);
    }
}

fn marker(window: &mut Window, area: Bounds<Pixels>, x: f32, color: Rgba, width: f32) {
    let left = f32::from(area.origin.x);
    if (left..left + f32::from(area.size.width)).contains(&x) {
        quad(
            window,
            x - width / 2.0,
            area.origin.y,
            width,
            area.size.height,
            color,
        );
    }
}

fn draw_wave(
    window: &mut Window,
    wave: Bounds<Pixels>,
    p: &Paint,
    loaded: &Loaded,
    area_left: f32,
) {
    let track = &p.track;
    let keep = track.keep();
    let rate = track.rate.max(1) as f64;
    let total = edit::length(&keep);
    let mid = f32::from(wave.center().y);
    let half = f32::from(wave.size.height) / 2.0 - 4.0;
    let frames_per_px = p.per_px * rate;
    let t_at = |x: f32| (p.start + (x - area_left) as f64 * p.per_px).max(0.0);
    let (from, to) = (
        f32::from(wave.origin.x) as i32,
        f32::from(wave.origin.x + wave.size.width) as i32,
    );
    // PERF: one 1-px quad per column instead of a path per segment.
    for x in from..to {
        let l0 = ((t_at(x as f32) - track.offset) * rate).max(0.0) as u64;
        let l1 = (l0 as f64 + frames_per_px).max(l0 as f64 + 1.0) as u64;
        if l0 >= total {
            break;
        }
        if let Some((lo, hi)) = column(&keep, loaded, l0, l1.min(total), frames_per_px) {
            let top = mid - hi * half;
            let bottom = mid - lo * half + 1.0;
            quad(
                window,
                x as f32,
                px(top),
                1.0,
                px((bottom - top).max(1.0)),
                p.color,
            );
        }
    }
}

fn column(
    keep: &[Span],
    loaded: &Loaded,
    t0: u64,
    t1: u64,
    frames_per_px: f64,
) -> Option<(f32, f32)> {
    let mut acc: Option<(f32, f32)> = None;
    let mut add = |lo: f32, hi: f32| {
        acc = Some(acc.map_or((lo, hi), |(a, b)| (a.min(lo), b.max(hi))));
    };
    let pcm = &loaded.pcm;
    let ch = pcm.channels.max(1) as usize;
    for span in edit::slice(keep, t0, t1) {
        let (s0, s1) = (span.start, span.end.min(pcm.frames()));
        if s0 >= s1 {
            continue;
        }
        if frames_per_px >= PEAK_BUCKET as f64 {
            let last =
                (((s1 - 1) / PEAK_BUCKET) as usize).min(loaded.peaks.len().saturating_sub(1));
            for &(l, h) in loaded.peaks.get((s0 / PEAK_BUCKET) as usize..=last)? {
                add(l, h);
            }
        } else {
            for f in pcm.samples[s0 as usize * ch..s1 as usize * ch].chunks_exact(ch) {
                let v = f.iter().sum::<f32>() / ch as f32;
                add(v, v);
            }
        }
    }
    acc
}
