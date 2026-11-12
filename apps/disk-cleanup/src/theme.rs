use gpui::{App, Rgba};
use ui_kit_gpui::theme::{Palette, Theme, hex};

pub use ui_kit_gpui::theme::{REGULAR, STRONG, fonts, lerp, radius, space, text, tint};

pub const CANVAS: Rgba = hex(0x18161F);
pub const PANEL: Rgba = hex(0x1F1D29);
pub const RAISED: Rgba = hex(0x2C2938);
pub const RAISED_HOVER: Rgba = hex(0x383447);
pub const LINE: Rgba = hex(0x322F40);
pub const LINE_STRONG: Rgba = hex(0x7668B8);
pub const SELECT: Rgba = hex(0x3D3655);

pub const TEXT: Rgba = hex(0xD8D5E3);
pub const TEXT_DIM: Rgba = hex(0x9590A6);
pub const TEXT_STRONG: Rgba = hex(0xF5F3FA);

pub const MASS: Rgba = hex(0xFF9A2E);
pub const REMOVE: Rgba = hex(0xF2508A);
pub const REMOVE_TEXT: Rgba = hex(0xFAB4CB);
pub const FREED: Rgba = hex(0x63C788);

pub const ICON_FOLDER: Rgba = hex(0x7C7696);
pub const ICON_FILE: Rgba = hex(0x6B6582);

pub const BAR_REST: f32 = 0.20;
pub const BAR_FOCUSED: f32 = 0.36;
pub const BAR_MARKED: f32 = 0.32;
pub const DRIVE_REST: f32 = 0.24;
pub const DRIVE_FOCUSED: f32 = 0.36;
pub const WINDOW_OUTLINE: f32 = 0.6;

pub const PALETTE: Palette = Palette {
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
};

pub mod layout {
    pub const WINDOW_WIDTH: f32 = 1300.0;
    pub const WINDOW_HEIGHT: f32 = 800.0;
    pub const WINDOW_MIN_WIDTH: f32 = 700.0;
    pub const WINDOW_MIN_HEIGHT: f32 = 400.0;
    pub const TITLE_HEIGHT: f32 = 42.0;
    pub const TITLE_INSET: f32 = 14.0;
    pub const WINDOW_BUTTON_WIDTH: f32 = 46.0;
    #[cfg(any(target_os = "linux", target_os = "freebsd"))]
    pub const GRIP: f32 = 5.0;
    pub const COL_WIDTH: f32 = 304.0;
    pub const HEADER_HEIGHT: f32 = 34.0;
    pub const ROW_HEIGHT: f32 = 26.0;
    pub const INSPECTOR_WIDTH: f32 = 340.0;
    pub const INSPECTOR_MIN_WIDTH: f32 = 290.0;
    pub const INSPECTOR_PAD: f32 = 18.0;
    pub const KEYS_HEIGHT: f32 = 144.0;
    pub const STATUS_PAD_X: f32 = 14.0;
    pub const STATUS_PAD_Y: f32 = 5.0;
    pub const STATUS_SPACING: f32 = 18.0;
    pub const SCREEN_WIDTH: f32 = 560.0;
    pub const WELCOME_TOP: f32 = 0.14;
    pub const SCANNING_TOP: f32 = 0.22;
    pub const DRIVE_CARD_HEIGHT: f32 = 64.0;
    pub const DRIVE_ARROW_SLOT: f32 = 44.0;
    pub const DELETE_BAR_WIDTH: f32 = 160.0;
}

pub fn install(cx: &mut App) {
    ui_kit_gpui::theme::install(
        cx,
        Theme {
            palette: PALETTE,
            body_preference: &["Bahnschrift", "Segoe UI"],
        },
    );
}
