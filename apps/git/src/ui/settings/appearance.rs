use gpui::{Context, Div, prelude::*};
use ui_kit_gpui::settings_appearance::appearance_row;
use ui_kit_gpui::settings_page::{card, section};

use super::SettingsWindow;

impl SettingsWindow {
    pub(super) fn appearance_section(&self, cx: &mut Context<Self>) -> Div {
        let row = appearance_row(cx, |s: &mut SettingsWindow, result, _| {
            s.note = result.err().map(|e| format!("Theme not saved: {e}").into());
        });
        section("Appearance", None).child(card().child(row))
    }
}
