use gpui::{Context, Entity, Window};
use ui_kit_gpui::text_field::{TextField, TextFieldEvent};

use super::diff_pane::FileDiffPane;

impl FileDiffPane {
    pub(super) fn on_find(
        &mut self,
        field: &Entity<TextField>,
        event: &TextFieldEvent,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        match event {
            TextFieldEvent::Changed => {
                let query = field.read(cx).text().to_string();
                self.view.update(cx, |v, cx| {
                    v.set_query(&query, cx);
                    v.next_match(cx);
                });
            }
            TextFieldEvent::Submit => self.view.update(cx, |v, cx| {
                v.next_match(cx);
            }),
            TextFieldEvent::Cancel => {
                field.update(cx, |f, cx| f.set_text("", cx));
                self.find_open = false;
                self.view.update(cx, |v, cx| v.set_query("", cx));
                window.focus(&self.focus, cx);
            }
        }
        cx.notify();
    }
}
