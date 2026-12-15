use gpui::{AnyElement, Div, IntoElement, SharedString, div, prelude::*, px};
use ui_kit_gpui::theme::{self, palette, text};

pub const PAGE_PAD: f32 = 32.0;
pub const BLOCK_GAP: f32 = 28.0;

pub fn page(title: &str, intro: &str) -> Div {
    let p = palette();
    div()
        .flex()
        .flex_col()
        .gap(px(BLOCK_GAP))
        .p(px(PAGE_PAD))
        .max_w(px(980.0))
        .child(
            div()
                .flex()
                .flex_col()
                .gap(px(6.0))
                .child(
                    div()
                        .text_size(px(text::SCREEN_TITLE))
                        .font_weight(theme::STRONG)
                        .text_color(p.text_strong)
                        .child(title.to_owned()),
                )
                .child(div().text_color(p.text_dim).child(intro.to_owned())),
        )
}

pub fn block(title: &str, note: Option<&str>, content: impl IntoElement) -> Div {
    let p = palette();
    div()
        .flex()
        .flex_col()
        .gap(px(10.0))
        .child(
            div()
                .flex()
                .items_center()
                .gap(px(10.0))
                .child(
                    div()
                        .text_size(px(text::SECTION))
                        .font_weight(theme::STRONG)
                        .text_color(p.text_strong)
                        .child(title.to_owned()),
                )
                .when_some(note, |d, note| {
                    d.child(
                        div()
                            .text_size(px(text::SMALL))
                            .text_color(p.text_dim)
                            .child(note.to_owned()),
                    )
                }),
        )
        .child(stage().child(content))
}

pub fn stage() -> Div {
    ui_kit_gpui::widgets::card().items_start().p(px(20.0))
}

pub fn caption(s: impl Into<SharedString>) -> Div {
    div()
        .text_size(px(text::SMALL))
        .text_color(palette().text_dim)
        .child(s.into())
}

pub fn labelled_item(label: impl Into<SharedString>, item: impl IntoElement) -> Div {
    div()
        .flex()
        .flex_col()
        .items_start()
        .gap(px(8.0))
        .child(item)
        .child(caption(label))
}

pub fn wrap_row(items: Vec<AnyElement>) -> Div {
    div()
        .w_full()
        .flex()
        .flex_wrap()
        .items_start()
        .gap(px(20.0))
        .children(items)
}
