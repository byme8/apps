use gpui::App;
use ui_kit_gpui::suite;
use ui_kit_gpui::theme;

pub mod layout {
    pub const WINDOW_WIDTH: f32 = 1300.0;
    pub const WINDOW_HEIGHT: f32 = 800.0;
    pub const WINDOW_MIN_WIDTH: f32 = 700.0;
    pub const WINDOW_MIN_HEIGHT: f32 = 400.0;
    pub const STATUS_PAD_X: f32 = 14.0;
    pub const STATUS_PAD_Y: f32 = 5.0;
    pub const STATUS_GAP: f32 = 18.0;
    pub const PID_WIDTH: f32 = 72.0;
    pub const STARTED_WIDTH: f32 = 128.0;
    pub const CPU_WIDTH: f32 = 88.0;
    pub const MEMORY_WIDTH: f32 = 104.0;
    pub const DISK_WIDTH: f32 = 104.0;
    pub const GPU_WIDTH: f32 = 88.0;
    pub const GPU_MEMORY_WIDTH: f32 = 116.0;
    pub const NETWORK_WIDTH: f32 = 104.0;
    pub const PID_UNIT_SLOT: f32 = 0.0;
    pub const STARTED_UNIT_SLOT: f32 = 0.0;
    pub const DISK_UNIT_SLOT: f32 = 32.0;
    pub const NETWORK_UNIT_SLOT: f32 = 34.0;
    pub const LIST_OVERDRAW: f32 = 200.0;
}

pub fn install(cx: &mut App) {
    theme::install(cx, suite::THEME);
}
