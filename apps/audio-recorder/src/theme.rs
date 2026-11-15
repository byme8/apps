use gpui::{App, Div, Rgba, SharedString, div, prelude::*, px};
use ui_kit_gpui::theme::{self as kit, Palette, Theme, hex};

pub use ui_kit_gpui::theme::{lerp, text, tint};

pub const CANVAS: Rgba = hex(0x171A1F);
pub const PANEL: Rgba = hex(0x1E2228);
pub const RAISED: Rgba = hex(0x2A2F38);
pub const RAISED_HOVER: Rgba = hex(0x353B46);
pub const LINE: Rgba = hex(0x30353E);
pub const LINE_STRONG: Rgba = hex(0x5C6778);
pub const SELECT: Rgba = hex(0x38404D);

pub const TEXT: Rgba = hex(0xD3D8E0);
pub const TEXT_DIM: Rgba = hex(0x8A93A2);
pub const TEXT_STRONG: Rgba = hex(0xF3F5F8);

pub const SIGNAL: Rgba = hex(0xE0A63A);
pub const RECORD: Rgba = hex(0xEE5C7C);
pub const RECORD_TEXT: Rgba = hex(0xF8B4C3);
pub const GOOD: Rgba = hex(0x63C788);

pub fn install(cx: &mut App) {
    kit::install(
        cx,
        Theme {
            palette: Palette {
                canvas: CANVAS,
                panel: PANEL,
                raised: RAISED,
                raised_hover: RAISED_HOVER,
                line: LINE,
                line_strong: LINE_STRONG,
                select: SELECT,
                text: TEXT,
                text_dim: TEXT_DIM,
                text_strong: TEXT_STRONG,
                accent: SIGNAL,
                danger: RECORD,
                danger_text: RECORD_TEXT,
                success: GOOD,
                icon: hex(0x748094),
                icon_dim: hex(0x5E6878),
            },
            body_preference: &["Bahnschrift", "Segoe UI"],
        },
    );
}

pub fn label(content: impl Into<SharedString>, size: f32, color: Rgba) -> Div {
    div().text_size(px(size)).text_color(color).child(content.into())
}

pub fn strong(content: impl Into<SharedString>, size: f32, color: Rgba) -> Div {
    label(content, size, color).font_weight(kit::STRONG)
}

pub fn dim(content: impl Into<SharedString>) -> Div {
    label(content, text::BODY, TEXT_DIM)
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
