use gpui::{ClickEvent, Context, Div, div, prelude::*, px};
use ui_kit_gpui::dialog::checkbox;

use crate::command_dialog::edit_store;
use crate::settings::Settings;
use crate::settings_view::{card, section};

impl Settings {
    pub fn appearance_section(&self, cx: &mut Context<Self>) -> Div {
        let on = self.store.read(cx).show_app_icons;
        let toggle = checkbox("settings-app-icons", "Show Windows app icons", on).on_click(
            cx.listener(|s: &mut Settings, _: &ClickEvent, _, cx| {
                let result = edit_store(&s.store, cx, |st| {
                    st.show_app_icons = !st.show_app_icons;
                    st.save()
                });
                crate::icons::reset(cx);
                s.note = result.err().map(|e| format!("Not saved: {e}").into());
                cx.notify();
            }),
        );
        section("Appearance", None)
            .child(card().child(div().px(px(12.0)).py(px(10.0)).child(toggle)))
    }
}
