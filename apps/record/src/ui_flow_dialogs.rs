use gpui::{Div, Window};
use ui_kit_gpui::dialog::fade_in;

use crate::app::App;
use crate::theme;

pub const OVERWRITE: &str = "Overwrite";

pub fn opacity(app: &mut App, now: f64, window: &mut Window) -> f32 {
    if crate::fixture::requested() {
        return 1.0;
    }
    fade_in(&mut app.ui.dialog_opened, app.dialog.is_some(), now, window)
}

pub fn overwrite_title(file: &str) -> String {
    format!("Overwrite {file}?")
}

pub fn overwrite_body() -> Div {
    theme::dim(
        "The file was changed outside Record since these changes were started. Overwriting replaces it for every track that uses it.",
    )
}
