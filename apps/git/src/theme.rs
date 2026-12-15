use gpui::App;
use ui_kit_gpui::suite;
use ui_kit_gpui::theme;

pub mod layout {
    pub const WINDOW_WIDTH: f32 = 1400.0;
    pub const WINDOW_HEIGHT: f32 = 860.0;
    pub const WINDOW_MIN_WIDTH: f32 = 800.0;
    pub const WINDOW_MIN_HEIGHT: f32 = 480.0;
}

pub fn install(cx: &mut App) {
    theme::install(cx, suite::THEME);
}
