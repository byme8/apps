use gpui::App;
use ui_kit_gpui::theme::{Palette, Theme, hex};

pub const PALETTE: Palette = Palette {
    canvas: hex(0x18161F),
    panel: hex(0x1F1D29),
    raised: hex(0x2C2938),
    raised_hover: hex(0x383447),
    line: hex(0x322F40),
    line_strong: hex(0x7668B8),
    select: hex(0x3D3655),
    text: hex(0xD8D5E3),
    text_dim: hex(0x9590A6),
    text_strong: hex(0xF5F3FA),
    accent: hex(0xFF9A2E),
    danger: hex(0xF2508A),
    danger_text: hex(0xFAB4CB),
    success: hex(0x63C788),
    icon: hex(0x7C7696),
    icon_dim: hex(0x6B6582),
};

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
    ui_kit_gpui::theme::install(
        cx,
        Theme {
            palette: PALETTE,
            body_preference: &["Bahnschrift", "Segoe UI"],
        },
    );
}
