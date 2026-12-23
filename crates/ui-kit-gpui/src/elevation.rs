use gpui::{BoxShadow, Hsla, Rgba, hsla, px};

use crate::theme::{self, ModeKind};

fn black(alpha: f32) -> Hsla {
    hsla(0.0, 0.0, 0.0, alpha)
}

fn white(alpha: f32) -> Hsla {
    hsla(0.0, 0.0, 1.0, alpha)
}

fn dark() -> bool {
    theme::mode() == ModeKind::Dark
}

const SIGMA_PER_CSS_BLUR: f32 = 0.5;

fn cast(y: f32, css_blur: f32, spread: f32, color: Hsla) -> BoxShadow {
    BoxShadow::new(px(0.0), px(y), color)
        .blur_radius(px(css_blur * SIGMA_PER_CSS_BLUR))
        .spread_radius(px(spread))
}

fn top_edge(color: Hsla) -> BoxShadow {
    BoxShadow::new(px(0.0), px(1.0), color).inset()
}

fn contact() -> Vec<BoxShadow> {
    if dark() {
        Vec::new()
    } else {
        vec![cast(1.0, 2.0, 0.0, black(0.05))]
    }
}

pub fn control() -> Vec<BoxShadow> {
    contact()
}

pub fn filled(fill: Rgba) -> Vec<BoxShadow> {
    vec![
        cast(1.0, 2.0, 0.0, Hsla::from(theme::tint(fill, 0.24))),
        top_edge(white(0.16)),
    ]
}

pub fn filled_pressed() -> Vec<BoxShadow> {
    vec![top_edge(black(0.08))]
}

pub fn focus_glow() -> Vec<BoxShadow> {
    let glow = Hsla::from(theme::tint(theme::palette().primary, 0.24));
    vec![
        BoxShadow::new(px(0.0), px(0.0), glow)
            .spread_radius(px(3.0))
            .inset(),
    ]
}

pub fn card() -> Vec<BoxShadow> {
    contact()
}

pub fn composer() -> Vec<BoxShadow> {
    contact()
}

pub fn tip() -> Vec<BoxShadow> {
    vec![
        cast(4.0, 6.0, -1.0, black(0.05)),
        cast(2.0, 4.0, -2.0, black(0.05)),
    ]
}

pub fn menu() -> Vec<BoxShadow> {
    if dark() {
        vec![cast(18.0, 44.0, -18.0, black(0.80))]
    } else {
        vec![cast(16.0, 40.0, -18.0, black(0.55))]
    }
}

pub fn dialog() -> Vec<BoxShadow> {
    if dark() {
        vec![cast(24.0, 72.0, -20.0, black(0.90)), top_edge(white(0.04))]
    } else {
        vec![cast(24.0, 64.0, -24.0, black(0.65))]
    }
}
