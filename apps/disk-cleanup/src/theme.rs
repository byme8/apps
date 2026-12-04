use gpui::App;
use ui_kit_gpui::suite;

pub use ui_kit_gpui::theme::{
    DISABLED_ALPHA, REGULAR, STRONG, fills, fonts, lerp, palette, radius, space, text, tint,
};

pub fn drive_rest() -> f32 {
    match ui_kit_gpui::theme::mode() {
        ui_kit_gpui::theme::ModeKind::Dark => 0.30,
        ui_kit_gpui::theme::ModeKind::Light => 0.20,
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
    pub const DRIVE_MARK: f32 = 3.0;
    pub const DRIVE_RULE: f32 = 5.0;
    pub const INSPECTOR_GAP: f32 = 8.0;
    pub const DELETE_BAR_WIDTH: f32 = 160.0;
}

pub fn install(cx: &mut App) {
    let hex = ui_kit_gpui::theme::hex;
    ui_kit_gpui::theme::install(cx, suite::with_accent(hex(0xFF8A1F), hex(0xC25400)));
}
