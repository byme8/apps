use gpui::{App, Context, Div, Entity, ScrollHandle, SharedString, div, prelude::*, px};
use ui_kit_gpui::diff_view::mono_family;
use ui_kit_gpui::markdown_select::MarkdownText;
use ui_kit_gpui::scrollbar::scrollbar;
use ui_kit_gpui::theme::{palette, radius, space, text};

use crate::ui::shell::Shell;

pub const MAX_HEIGHT: f32 = 320.0;

pub fn mono(shown: impl Into<SharedString>, cx: &App) -> Div {
    div()
        .w_full()
        .min_w_0()
        .font_family(mono_family(cx))
        .text_size(px(text::MONOSPACE))
        .line_height(px(text::LINE_BODY))
        .text_color(palette().text)
        .child(shown.into())
}

fn boxed(content: Div) -> Div {
    content
        .px(px(space::INSET_PAD))
        .py(px(space::INSET_PAD_Y))
        .rounded(px(radius::ROW))
        .bg(palette().raised)
}

pub fn block(shown: impl Into<SharedString>, cx: &App) -> Div {
    boxed(mono(shown, cx))
}

pub struct TextPane {
    text: Entity<MarkdownText>,
    scroll: ScrollHandle,
}

impl TextPane {
    pub fn new(cx: &mut Context<Shell>) -> Self {
        Self {
            text: cx.new(|cx| MarkdownText::new(cx).with_label("Output")),
            scroll: ScrollHandle::new(),
        }
    }

    pub fn show(&self, text: &str, cx: &mut Context<Shell>) {
        let text = text.to_string();
        self.text.update(cx, |shown, cx| shown.set_plain(text, cx));
    }

    pub fn selected_text(&self, cx: &App) -> Option<String> {
        self.text.read(cx).selected_text()
    }

    pub fn render(&self, id: SharedString) -> Div {
        let overflows = self.scroll.max_offset().y > px(0.0);
        div()
            .w_full()
            .relative()
            .child(
                boxed(div().w_full().min_w_0().child(self.text.clone()))
                    .id(id.clone())
                    .max_h(px(MAX_HEIGHT))
                    .overflow_y_scroll()
                    .track_scroll(&self.scroll)
                    .when(overflows, |d| d.occlude()),
            )
            .child(scrollbar(
                SharedString::from(format!("{id}-bar")),
                self.scroll.clone(),
            ))
    }
}
