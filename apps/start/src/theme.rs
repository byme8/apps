use gpui::App;
use ui_kit_gpui::suite;

pub mod layout {
    pub const WINDOW_WIDTH: f32 = 680.0;
    pub const WINDOW_HEIGHT: f32 = 440.0;
}

pub fn install(cx: &mut App) {
    ui_kit_gpui::theme::install(cx, suite::THEME);
    ui_kit_gpui::appearance_store::follow_saved(cx);
}
