use eframe::egui::{self, Color32};
use ui_kit::{FontSource, Palette, TextSizes, Theme, Typeface};

pub use ui_kit::theme::{body, strong, tint};
pub use ui_kit::widgets::{icons, meter, outline};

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

pub const MASS: Color32 = Color32::from_rgb(0xE0, 0xA6, 0x3A);
pub const REMOVE: Color32 = Color32::from_rgb(0xEE, 0x5C, 0x7C);
pub const REMOVE_TEXT: Color32 = Color32::from_rgb(0xF8, 0xB4, 0xC3);
pub const FREED: Color32 = Color32::from_rgb(0x63, 0xC7, 0x88);

const ICON_FOLDER: Color32 = Color32::from_rgb(0x74, 0x80, 0x94);
const ICON_FILE: Color32 = Color32::from_rgb(0x5E, 0x68, 0x78);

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
