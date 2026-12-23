use std::cell::Cell;

use gpui::{App, Context, Div, Entity, ScrollHandle, SharedString, div, prelude::*, px};
use ui_kit_gpui::diff_view::mono_family;
use ui_kit_gpui::highlight::Lang;
use ui_kit_gpui::markdown_select::MarkdownText;
use ui_kit_gpui::scrollbar::scrollbar;
use ui_kit_gpui::theme::{palette, radius, space, text};

use super::tool_body::Home;
use crate::ui::pane::Pane;

pub const MAX_HEIGHT: f32 = 320.0;

const DETAIL_TEXT: f32 = 11.0;
const DETAIL_LINE: f32 = 17.875;
const ASKED_LINE: f32 = 20.0;

pub fn mono(shown: impl IntoElement, cx: &App) -> Div {
    div()
        .w_full()
        .min_w_0()
        .font_family(mono_family(cx))
        .text_size(px(text::MONOSPACE))
        .line_height(px(text::LINE_BODY))
        .text_color(palette().text)
        .child(shown)
}

pub fn detail(shown: impl IntoElement, cx: &App) -> Div {
    div()
        .w_full()
        .min_w_0()
        .font_family(mono_family(cx))
        .text_size(px(DETAIL_TEXT))
        .line_height(px(DETAIL_LINE))
        .text_color(palette().text_dim)
        .child(shown)
}

pub fn block(shown: impl IntoElement, cx: &App) -> Div {
    let p = palette();
    mono(shown, cx)
        .text_size(px(text::SMALL))
        .line_height(px(ASKED_LINE))
        .px(px(space::BUTTON_PAD_X))
        .py(px(space::INSET_PAD_Y))
        .rounded(px(radius::BUTTON))
        .border_1()
        .border_color(p.line)
        .bg(p.canvas)
}

pub struct TextPane {
    text: Entity<MarkdownText>,
    is_code: Cell<bool>,
    scroll: ScrollHandle,
}

impl TextPane {
    pub fn new(cx: &mut Context<Pane>) -> Self {
        Self {
            text: cx.new(|cx| {
                MarkdownText::new(cx)
                    .with_label("Output")
                    .with_inherited_text()
            }),
            is_code: Cell::new(false),
            scroll: ScrollHandle::new(),
        }
    }

    pub fn show(&self, text: &str, language: Option<Lang>, cx: &mut Context<Pane>) {
        let text = text.to_string();
        self.is_code.set(language.is_some());
        self.text
            .update(cx, |shown, cx| shown.set_code(text, language, cx));
    }

    pub fn selected_text(&self, cx: &App) -> Option<String> {
        self.text.read(cx).selected_text()
    }

    pub fn render(&self, id: SharedString, home: Home, cx: &App) -> Div {
        let text = self.text.clone();
        let p = palette();
        let ink = if self.is_code.get() {
            p.text
        } else {
            p.text_dim
        };
        if home == Home::Panel {
            return div()
                .w_full()
                .min_w_0()
                .text_size(px(text::SMALL))
                .line_height(px(text::LINE_SMALL))
                .text_color(ink)
                .child(text);
        }
        let overflows = self.scroll.max_offset().y > px(0.0);
        div()
            .w_full()
            .relative()
            .child(
                div()
                    .id(id.clone())
                    .w_full()
                    .min_w_0()
                    .max_h(px(MAX_HEIGHT))
                    .overflow_y_scroll()
                    .track_scroll(&self.scroll)
                    .when(overflows, |d| d.occlude())
                    .child(detail(text, cx).text_color(ink)),
            )
            .child(scrollbar(
                SharedString::from(format!("{id}-bar")),
                self.scroll.clone(),
            ))
    }
}
