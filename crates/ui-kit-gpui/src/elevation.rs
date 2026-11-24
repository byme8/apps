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

fn lift() -> BoxShadow {
    BoxShadow::new(px(0.0), px(1.0), black(0.05)).blur_radius(px(2.0))
}

pub fn control() -> Vec<BoxShadow> {
    let edge = if dark() {
        BoxShadow::new(px(0.0), px(1.0), white(0.06)).inset()
    } else {
        BoxShadow::new(px(0.0), px(-1.0), black(0.04)).inset()
    };
    vec![lift(), edge]
}

pub fn filled(fill: Rgba) -> Vec<BoxShadow> {
    vec![
        BoxShadow::new(px(0.0), px(1.0), Hsla::from(theme::tint(fill, 0.24))).blur_radius(px(2.0)),
        BoxShadow::new(px(0.0), px(1.0), white(0.16)).inset(),
    ]
}

pub fn filled_pressed() -> Vec<BoxShadow> {
    vec![BoxShadow::new(px(0.0), px(1.0), black(0.08)).inset()]
}

pub fn focus_glow() -> Vec<BoxShadow> {
    let glow = Hsla::from(theme::tint(theme::palette().accent, 0.24));
    vec![BoxShadow::new(px(0.0), px(0.0), glow).spread_radius(px(3.0)).inset()]
}

pub fn card() -> Vec<BoxShadow> {
    vec![lift()]
}

pub fn tip() -> Vec<BoxShadow> {
    vec![
        BoxShadow::new(px(0.0), px(4.0), black(0.05))
            .blur_radius(px(6.0))
            .spread_radius(px(-1.0)),
    ]
}

pub fn menu() -> Vec<BoxShadow> {
    let (y, blur, alpha) = if dark() { (18.0, 44.0, 0.80) } else { (16.0, 40.0, 0.55) };
    vec![
        BoxShadow::new(px(0.0), px(y), black(alpha))
            .blur_radius(px(blur))
            .spread_radius(px(-18.0)),
    ]
}

pub fn dialog() -> Vec<BoxShadow> {
    if dark() {
        vec![
            BoxShadow::new(px(0.0), px(1.0), white(0.04)).inset(),
            BoxShadow::new(px(0.0), px(24.0), black(0.90))
                .blur_radius(px(72.0))
                .spread_radius(px(-20.0)),
        ]
    } else {
        vec![
            BoxShadow::new(px(0.0), px(24.0), black(0.65))
                .blur_radius(px(64.0))
                .spread_radius(px(-24.0)),
        ]
    }
}
