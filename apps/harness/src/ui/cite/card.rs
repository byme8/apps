use gpui::{AnyElement, App, Div, Role, SharedString, Stateful, div, prelude::*, px};
use ui_kit_gpui::diff_view::mono_family;
use ui_kit_gpui::theme::{palette, radius, space, stroke, text};
use ui_kit_gpui::widgets::labelled_as;

use crate::thread::citation::{Citation, Source};

const TEXT_LEFT: f32 = space::ITEM_X + stroke::HAIRLINE;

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
    comment: Option<AnyElement>,
    cx: &App,
) -> Stateful<Div> {
    let p = palette();
    let source = citation.source.label();
    let name = format!("Citation {number}, {source}");
    let quote = SharedString::from(citation.quote.clone());
    let is_code = matches!(citation.source, Source::Diff { .. });
    let quoted = div()
        .w_full()
        .min_w_0()
        .border_l_2()
        .border_color(p.line_strong)
        .pl(px(TEXT_LEFT - stroke::BOLD))
        .text_color(p.text_dim)
        .when(is_code, |d| {
            d.font_family(mono_family(cx))
                .text_size(px(text::MONOSPACE))
        })
        .child(quote.clone());
    labelled_as(div().id(id), Role::Group, name)
        .aria_value(quote)
        .relative()
        .flex_none()
        .w_full()
        .min_w_0()
        .flex()
        .flex_col()
        .gap(px(space::ITEM_Y))
        .p(px(space::ITEM_X))
        .rounded(px(radius::ROW))
        .border(px(stroke::HAIRLINE))
        .border_color(p.line)
        .bg(p.canvas)
        .text_size(px(text::BODY))
        .line_height(px(text::LINE_BODY))
        .child(
            div()
                .w_full()
                .pl(px(TEXT_LEFT))
                .pr(px(space::CONTROL_HEIGHT))
                .truncate()
                .text_size(px(text::SMALL))
                .line_height(px(text::LINE_SMALL))
                .text_color(p.text_dim)
                .child(source),
        )
        .child(quoted)
        .children(comment)
}
