use gpui::Rgba;

use crate::theme_mode::{ModeKind, mode, palette};

pub fn tint(color: Rgba, alpha: f32) -> Rgba {
    Rgba {
        a: color.a * alpha,
        ..color
    }
}

pub fn lerp(from: Rgba, to: Rgba, t: f32) -> Rgba {
    let t = t.clamp(0.0, 1.0);
    let mix = |a: f32, b: f32| a + (b - a) * t;
    Rgba {
        r: mix(from.r, to.r),
        g: mix(from.g, to.g),
        b: mix(from.b, to.b),
        a: mix(from.a, to.a),
    }
}

const QUIET_HOVER: f32 = 0.04;
const OUTLINED_HOVER_DARK: f32 = 0.07;
const OUTLINED_HOVER_LIGHT: f32 = 0.5;

pub fn quiet_hover() -> Rgba {
    let p = palette();
    match mode() {
        ModeKind::Dark => tint(p.text_strong, QUIET_HOVER),
        ModeKind::Light => p.control_hover,
    }
}

pub fn outlined_hover() -> Rgba {
    let p = palette();
    match mode() {
        ModeKind::Dark => tint(p.text_strong, OUTLINED_HOVER_DARK),
        ModeKind::Light => lerp(p.control, p.control_hover, OUTLINED_HOVER_LIGHT),
    }
}

fn luminance(c: Rgba) -> f32 {
    let lin = |v: f32| {
        if v <= 0.04045 {
            v / 12.92
        } else {
            ((v + 0.055) / 1.055).powf(2.4)
        }
    };
    0.2126 * lin(c.r) + 0.7152 * lin(c.g) + 0.0722 * lin(c.b)
}

pub fn contrast(a: Rgba, b: Rgba) -> f32 {
    let (la, lb) = (luminance(a), luminance(b));
    (la.max(lb) + 0.05) / (la.min(lb) + 0.05)
}

pub fn split_size(text: &str) -> (&str, &str) {
    text.rsplit_once(' ').unwrap_or((text, ""))
}

pub fn size_color(unit: &str) -> Rgba {
    let p = palette();
    match unit {
        "B" | "KB" => p.text_dim,
        "MB" => p.text,
        _ => p.text_strong,
    }
}
