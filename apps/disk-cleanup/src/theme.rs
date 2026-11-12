use eframe::egui::{self, Color32};
use ui_kit::{FontSource, Palette, TextSizes, Theme, Typeface};

pub use ui_kit::theme::{body, strong, tint};
pub use ui_kit::widgets::{icons, meter, outline};

pub const CANVAS: Color32 = Color32::from_rgb(0x18, 0x16, 0x1F);
pub const PANEL: Color32 = Color32::from_rgb(0x1F, 0x1D, 0x29);
pub const RAISED: Color32 = Color32::from_rgb(0x2C, 0x29, 0x38);
pub const RAISED_HOVER: Color32 = Color32::from_rgb(0x38, 0x34, 0x47);
pub const LINE: Color32 = Color32::from_rgb(0x32, 0x2F, 0x40);
pub const LINE_STRONG: Color32 = Color32::from_rgb(0x76, 0x68, 0xB8);
pub const SELECT: Color32 = Color32::from_rgb(0x3D, 0x36, 0x55);

pub const TEXT: Color32 = Color32::from_rgb(0xD8, 0xD5, 0xE3);
pub const TEXT_DIM: Color32 = Color32::from_rgb(0x95, 0x90, 0xA6);
pub const TEXT_STRONG: Color32 = Color32::from_rgb(0xF5, 0xF3, 0xFA);

pub const MASS: Color32 = Color32::from_rgb(0xFF, 0x9A, 0x2E);
pub const REMOVE: Color32 = Color32::from_rgb(0xF2, 0x50, 0x8A);
pub const REMOVE_TEXT: Color32 = Color32::from_rgb(0xFA, 0xB4, 0xCB);
pub const FREED: Color32 = Color32::from_rgb(0x63, 0xC7, 0x88);

const ICON_FOLDER: Color32 = Color32::from_rgb(0x7C, 0x76, 0x96);
const ICON_FILE: Color32 = Color32::from_rgb(0x6B, 0x65, 0x82);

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
            accent: MASS,
            danger: REMOVE,
            danger_text: REMOVE_TEXT,
            success: FREED,
            icon: ICON_FOLDER,
            icon_dim: ICON_FILE,
        },
        typeface: Typeface {
            regular: vec![
                FontSource::system("bahnschrift.ttf").weight(400.0),
                FontSource::system("segoeui.ttf"),
            ],
            strong: vec![
                FontSource::system("bahnschrift.ttf").weight(600.0),
                FontSource::system("seguisb.ttf"),
            ],
        },
        text: TextSizes::default(),
    }
    .install(ctx);
}

pub fn split_size(text: &str) -> (&str, &str) {
    text.rsplit_once(' ').unwrap_or((text, ""))
}

pub fn size_color(unit: &str) -> Color32 {
    match unit {
        "B" | "KB" => TEXT_DIM,
        "MB" => TEXT,
        _ => TEXT_STRONG,
    }
}
