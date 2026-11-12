use eframe::egui::{self, Color32};
use ui_kit::{FontSource, Palette, TextSizes, Theme, Typeface};

pub use ui_kit::theme::{body, strong, tint};

pub const CANVAS: Color32 = Color32::from_rgb(0x17, 0x1A, 0x1F);
pub const PANEL: Color32 = Color32::from_rgb(0x1E, 0x22, 0x28);
pub const RAISED: Color32 = Color32::from_rgb(0x2A, 0x2F, 0x38);
pub const RAISED_HOVER: Color32 = Color32::from_rgb(0x35, 0x3B, 0x46);
pub const LINE: Color32 = Color32::from_rgb(0x30, 0x35, 0x3E);
pub const LINE_STRONG: Color32 = Color32::from_rgb(0x5C, 0x67, 0x78);
pub const SELECT: Color32 = Color32::from_rgb(0x38, 0x40, 0x4D);

pub const TEXT: Color32 = Color32::from_rgb(0xD3, 0xD8, 0xE0);
pub const TEXT_DIM: Color32 = Color32::from_rgb(0x8A, 0x93, 0xA2);
pub const TEXT_STRONG: Color32 = Color32::from_rgb(0xF3, 0xF5, 0xF8);

pub const SIGNAL: Color32 = Color32::from_rgb(0xE0, 0xA6, 0x3A);
pub const RECORD: Color32 = Color32::from_rgb(0xEE, 0x5C, 0x7C);
pub const RECORD_TEXT: Color32 = Color32::from_rgb(0xF8, 0xB4, 0xC3);
pub const GOOD: Color32 = Color32::from_rgb(0x63, 0xC7, 0x88);

const BAHNSCHRIFT_LOWERED: f32 = 0.1;

pub fn install(ctx: &egui::Context) {
    Theme {
        dark: true,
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
            icon: Color32::from_rgb(0x74, 0x80, 0x94),
            icon_dim: Color32::from_rgb(0x5E, 0x68, 0x78),
        },
        typeface: Typeface {
            regular: vec![
                FontSource::system("bahnschrift.ttf").weight(400.0).lowered(BAHNSCHRIFT_LOWERED),
                FontSource::system("segoeui.ttf"),
            ],
            strong: vec![
                FontSource::system("bahnschrift.ttf").weight(600.0).lowered(BAHNSCHRIFT_LOWERED),
                FontSource::system("seguisb.ttf"),
            ],
        },
        text: TextSizes::default(),
    }
    .install(ctx);
}

pub fn clock(seconds: f64) -> String {
    let s = seconds.max(0.0);
    let m = (s / 60.0).floor();
    format!("{}:{:05.2}", m as u64, s - m * 60.0)
}
