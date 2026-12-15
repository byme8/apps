use gpui::App;
use ui_kit_gpui::suite;
use ui_kit_gpui::theme;

pub mod layout {
    pub const WINDOW_WIDTH: f32 = 1300.0;
    pub const WINDOW_HEIGHT: f32 = 800.0;
    pub const WINDOW_MIN_WIDTH: f32 = 700.0;
    pub const WINDOW_MIN_HEIGHT: f32 = 400.0;
    pub const PID_WIDTH: f32 = 64.0;
    pub const STARTED_WIDTH: f32 = 100.0;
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
    pub const PERCENT_UNIT_SLOT: f32 = 14.0;
    pub const TITLE_COMPACT_WIDTH: f32 = 880.0;
    pub const PROCESSES_LEAD_MIN: f32 = 88.0;
    pub const PERFORMANCE_LEAD_MIN: f32 = 104.0;
    pub const LIST_OVERDRAW: f32 = 200.0;
    pub const PERF_NARROW_WIDTH: f32 = 900.0;
}

pub fn install(cx: &mut App) {
    theme::install(cx, suite::THEME);
}
