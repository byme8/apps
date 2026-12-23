use gpui::{Context, Div, div, prelude::*, px};
use ui_kit_gpui::glyph;
use ui_kit_gpui::theme::{palette, space, text};
use ui_kit_gpui::widgets::{icon_button, labelled, tip};

use super::Shell;
use super::saving::UNSAID;

#[derive(Default)]
pub struct Notes {
    hidden: Option<String>,
}

impl Shell {
    fn note(&self) -> Option<String> {
        let note = self.store.failure().or_else(|| {
            let doing = self.store.doing().filter(|(_, elapsed)| *elapsed >= UNSAID);
            let doing = doing.map(|(doing, _)| doing.said().to_string());
            let told: Vec<String> = doing.into_iter().chain(self.store.notices()).collect();
            (!told.is_empty()).then(|| told.join(" "))
        });
        note.filter(|note| self.notes.hidden.as_ref() != Some(note))
    }

    pub(super) fn note_line(&self, cx: &mut Context<Self>) -> Option<Div> {
        let p = palette();
        let note = self.note()?;
        let hidden = note.clone();
        let hide = labelled(icon_button("hide-note", glyph::X, None, true), "Hide note")
            .flex_none()
            .tooltip(tip("Hide"))
            .on_click(cx.listener(move |shell, _, _, cx| {
                shell.notes.hidden = Some(hidden.clone());
                cx.notify();
            }));
        let line = div()
            .id("store-note")
            .flex_1()
            .min_w_0()
            .py(px((space::CONTROL_HEIGHT - text::LINE_SMALL) / 2.0))
            .whitespace_normal()
            .text_size(px(text::SMALL))
            .line_height(px(text::LINE_SMALL))
            .text_color(p.text_dim)
            .child(note);
        Some(
            div()
                .flex_none()
                .w_full()
                .flex()
                .items_start()
                .gap(px(space::ITEM_X))
                .pl(px(space::INSET_PAD))
                .pr(px(space::ITEM_X))
                .py(px(space::MENU_MARGIN))
                .bg(p.panel)
                .child(line)
                .child(hide),
        )
    }
}
