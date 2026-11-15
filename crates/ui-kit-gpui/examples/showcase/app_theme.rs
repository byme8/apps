use gpui::{App, Rgba};
use ui_kit_gpui::theme::{Appearance, Mode, Palette, Theme, hex};

pub use ui_kit_gpui::theme::{REGULAR, STRONG, fonts, radius, space, text, tint};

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

pub const DRIVE_REST: f32 = 0.24;
pub const DRIVE_FOCUSED: f32 = 0.36;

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
    on_fill: CANVAS,
};

pub const LIGHT_PALETTE: Palette = Palette {
    canvas: hex(0xFBFAFD),
    panel: hex(0xF2F0F7),
    raised: hex(0xE7E4EF),
    raised_hover: hex(0xDBD7E6),
    line: hex(0xDEDAE7),
    line_strong: hex(0x6E60B0),
    select: hex(0xDCD5F2),
    text: hex(0x2B2737),
    text_dim: hex(0x625C74),
    text_strong: hex(0x17141F),
    accent: hex(0xB65A00),
    danger: hex(0xC2185B),
    danger_text: hex(0xA3134B),
    success: hex(0x1E7543),
    icon: hex(0x6F6989),
    icon_dim: hex(0x827C9A),
    on_fill: hex(0xFFFFFF),
};

pub const BODY_PREFERENCE: &[&str] = &["Bahnschrift", "Segoe UI"];

pub const fn theme() -> Theme {
    Theme {
        dark: Mode::dark(PALETTE),
        light: Mode::light(LIGHT_PALETTE),
        body_preference: BODY_PREFERENCE,
    }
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
