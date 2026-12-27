use gpui::{AnyElement, App, Div, Role, SharedString, Stateful, div, prelude::*, px};
use ui_kit_gpui::diff_view::mono_family;
use ui_kit_gpui::theme::{self, ModeKind, palette, radius, space, stroke, text};
use ui_kit_gpui::widgets::labelled_as;

use crate::thread::citation::{Citation, Source};

const SHADE_DARK: f32 = 0.35;
const SHADE_LIGHT: f32 = 0.1;
const QUOTE_LIGHT: f32 = 0.65;
const TITLE_ALPHA: f32 = 0.8;
const QUOTE_LINE: f32 = 20.0;

pub fn comment_frame(content: impl IntoElement) -> Div {
    div()
        .w_full()
        .min_w_0()
        .px(px(space::ITEM_X))
        .py(px(space::ITEM_Y))
        .rounded(px(radius::ROW))
        .border(px(stroke::HAIRLINE))
        .border_color(gpui::transparent_black())
        .child(content)
}

pub fn card(
    id: SharedString,
    number: usize,
    citation: &Citation,
    shown: impl IntoElement,
    comment: Option<AnyElement>,
    cx: &App,
) -> Stateful<Div> {
    let p = palette();
    let source = citation.source.label();
    let name = format!("Citation {number}, {source}");
    let quote = SharedString::from(citation.quote.clone());
    let is_code = matches!(citation.source, Source::Diff { .. });
    let (shade, quote_ink) = match theme::mode() {
        ModeKind::Dark => (SHADE_DARK, p.text_dim),
        ModeKind::Light => (SHADE_LIGHT, theme::tint(p.text, QUOTE_LIGHT)),
    };
    let quoted = div()
        .w_full()
        .min_w_0()
        .text_color(quote_ink)
        .when(is_code, |d| {
            d.font_family(mono_family(cx))
                .text_size(px(text::MONOSPACE))
        })
        .child(shown);
    labelled_as(div().id(id), Role::Group, name)
        .aria_value(quote)
        .relative()
        .flex_none()
        .w_full()
        .min_w_0()
        .flex()
        .flex_col()
        .gap(px(space::ITEM_Y))
        .text_size(px(text::READING))
        .line_height(px(QUOTE_LINE))
        .child(
            div()
                .w_full()
                .min_w_0()
                .px(px(space::BUTTON_PAD_X))
                .py(px(space::ITEM_Y))
                .rounded(px(radius::BUTTON))
                .bg(theme::hex_alpha(0x00_00_00, shade))
                .child(
                    div()
                        .w_full()
                        .pr(px(space::CONTROL_HEIGHT))
                        .truncate()
                        .text_size(px(text::SMALL))
                        .line_height(px(text::LINE_SMALL))
                        .font_weight(theme::MEDIUM)
                        .text_color(theme::tint(p.text, TITLE_ALPHA))
                        .child(source),
                )
                .child(quoted),
        )
        .children(comment)
}
