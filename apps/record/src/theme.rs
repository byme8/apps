use gpui::{App, Div, Rgba, SharedString, div, prelude::*, px};
use ui_kit_gpui::suite;
use ui_kit_gpui::theme::{self as kit, ModeKind};

pub use ui_kit_gpui::theme::{lerp, palette, text, tint};

const SELECTION_ALPHA_DARK: f32 = 0.18;
const SELECTION_ALPHA_LIGHT: f32 = 0.28;

pub fn install(cx: &mut App) {
    kit::install(cx, suite::THEME);
}

pub fn body_font(cx: &App) -> SharedString {
    kit::fonts(cx).body.clone()
}

pub fn selection_alpha() -> f32 {
    match kit::mode() {
        ModeKind::Dark => SELECTION_ALPHA_DARK,
        ModeKind::Light => SELECTION_ALPHA_LIGHT,
    }
}

pub fn label(content: impl Into<SharedString>, size: f32, color: Rgba) -> Div {
    div()
        .text_size(px(size))
        .text_color(color)
        .child(content.into())
}

pub fn strong(content: impl Into<SharedString>, size: f32, color: Rgba) -> Div {
    label(content, size, color).font_weight(kit::STRONG)
}

pub fn dim(content: impl Into<SharedString>) -> Div {
    label(content, text::BODY, palette().text_dim)
}

pub fn clock(seconds: f64) -> String {
    let s = seconds.max(0.0);
    let m = (s / 60.0).floor();
    format!("{}:{:05.2}", m as u64, s - m * 60.0)
}

pub fn parse_clock(input: &str) -> Option<f64> {
    let input = input.trim();
    let seconds = match input.split_once(':') {
        Some((m, s)) => m.trim().parse::<f64>().ok()? * 60.0 + s.trim().parse::<f64>().ok()?,
        None => input.parse().ok()?,
    };
    seconds.is_finite().then_some(seconds.max(0.0))
}
