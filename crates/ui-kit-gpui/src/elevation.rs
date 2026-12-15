use gpui::{BoxShadow, Hsla, Rgba, hsla, px};

use crate::theme::{self, ModeKind};

fn black(alpha: f32) -> Hsla {
    hsla(0.0, 0.0, 0.0, alpha)
}

fn dark() -> bool {
    theme::mode() == ModeKind::Dark
}

fn lighter_layers() -> (Hsla, Hsla) {
    if dark() {
        (black(0.06), black(0.12))
    } else {
        (black(0.02), black(0.04))
    }
}

fn darker_layers() -> (Hsla, Hsla) {
    if dark() {
        (black(0.2), black(0.4))
    } else {
        (black(0.15), black(0.2))
    }
}

fn level(contact_y: f32, contact_blur: f32, cast_y: f32, cast_blur: f32) -> Vec<BoxShadow> {
    let (contact, cast) = lighter_layers();
    vec![
        BoxShadow::new(px(0.0), px(contact_y), contact).blur_radius(px(contact_blur)),
        BoxShadow::new(px(0.0), px(cast_y), cast).blur_radius(px(cast_blur)),
    ]
}

pub fn level_1() -> Vec<BoxShadow> {
    let (edge, cast) = darker_layers();
    vec![
        BoxShadow::new(px(0.0), px(0.0), edge).blur_radius(px(1.0)),
        BoxShadow::new(px(0.0), px(1.0), cast).blur_radius(px(2.0)),
    ]
}

pub fn level_2() -> Vec<BoxShadow> {
    level(0.25, 0.75, 2.0, 6.0)
}

pub fn level_3() -> Vec<BoxShadow> {
    level(0.375, 1.5, 3.0, 12.0)
}

pub fn level_4() -> Vec<BoxShadow> {
    level(0.5, 2.0, 4.0, 16.0)
}

pub fn control() -> Vec<BoxShadow> {
    Vec::new()
}

pub fn filled(_fill: Rgba) -> Vec<BoxShadow> {
    Vec::new()
}

pub fn filled_pressed() -> Vec<BoxShadow> {
    Vec::new()
}

pub fn focus_glow() -> Vec<BoxShadow> {
    let glow = Hsla::from(theme::tint(theme::palette().accent, 0.24));
    vec![
        BoxShadow::new(px(0.0), px(0.0), glow)
            .spread_radius(px(3.0))
            .inset(),
    ]
}

pub fn card() -> Vec<BoxShadow> {
    level_2()
}

pub fn tip() -> Vec<BoxShadow> {
    level_2()
}

pub fn menu() -> Vec<BoxShadow> {
    level_3()
}

pub fn dialog() -> Vec<BoxShadow> {
    level_4()
}
