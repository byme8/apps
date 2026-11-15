use gpui::{App, Rgba};
use ui_kit_gpui::suite;
use ui_kit_gpui::theme::{Appearance, Palette, Theme};

pub use ui_kit_gpui::suite::BODY_PREFERENCE;
pub use ui_kit_gpui::theme::{REGULAR, STRONG, fonts, radius, space, text, tint};

pub const PALETTE: Palette = suite::DARK;
pub const LIGHT_PALETTE: Palette = suite::LIGHT;

pub const CANVAS: Rgba = PALETTE.canvas;
pub const PANEL: Rgba = PALETTE.panel;
pub const RAISED: Rgba = PALETTE.raised;
pub const RAISED_HOVER: Rgba = PALETTE.raised_hover;
pub const LINE: Rgba = PALETTE.line;
pub const LINE_STRONG: Rgba = PALETTE.line_strong;
pub const SELECT: Rgba = PALETTE.select;

pub const TEXT: Rgba = PALETTE.text;
pub const TEXT_DIM: Rgba = PALETTE.text_dim;
pub const TEXT_STRONG: Rgba = PALETTE.text_strong;

pub const MASS: Rgba = PALETTE.accent;
pub const REMOVE: Rgba = PALETTE.danger;
pub const REMOVE_TEXT: Rgba = PALETTE.danger_text;
pub const FREED: Rgba = PALETTE.success;

pub const ICON_FOLDER: Rgba = PALETTE.icon;
pub const ICON_FILE: Rgba = PALETTE.icon_dim;

pub const DRIVE_REST: f32 = 0.24;
pub const DRIVE_FOCUSED: f32 = 0.36;

pub const fn theme() -> Theme {
    suite::THEME
}

pub mod layout {
    pub const WINDOW_WIDTH: f32 = 1300.0;
    pub const WINDOW_HEIGHT: f32 = 800.0;
    pub const WINDOW_MIN_WIDTH: f32 = 700.0;
    pub const WINDOW_MIN_HEIGHT: f32 = 400.0;
    pub use ui_kit_gpui::chrome::TITLE_HEIGHT;
    pub use ui_kit_gpui::columns::{COL_WIDTH, ROW_HEIGHT};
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
    ui_kit_gpui::theme::install(cx, theme());
    let appearance = match std::env::var("SHOWCASE_MODE").as_deref() {
        Ok("light") => Appearance::Light,
        Ok("dark") => Appearance::Dark,
        _ => Appearance::System,
    };
    ui_kit_gpui::theme::set_appearance(appearance, cx);
}
