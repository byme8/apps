use gpui::{Div, Role, SharedString, Stateful, div, prelude::*, px};
use ui_kit_gpui::theme::{self, palette, space, stroke, text};
use ui_kit_gpui::widgets::labelled_as;
use ui_kit_gpui::{chrome, snapshot};

const FOLDER_MIN: f32 = 48.0;
const SHORT_NAME: usize = 6;

pub(super) fn folder_label(name: &SharedString) -> Stateful<Div> {
    let label = labelled_as(
        div().id("title-folder"),
        Role::Label,
        format!("Folder: {name}"),
    )
    .relative()
    .truncate()
    .text_size(px(text::READING))
    .line_height(px(text::LINE_CONTROL))
    .text_color(palette().text_dim)
    .children(snapshot::control("title folder", name, true))
    .child(name.clone());
    if name.chars().count() <= SHORT_NAME {
        label.flex_none()
    } else {
        label
            .flex_shrink(chrome::BREADCRUMB_GIVE_WAY)
            .min_w(px(FOLDER_MIN))
    }
}

pub(super) fn mark() -> Div {
    div()
        .flex_none()
        .ml(px(space::ITEM_X))
        .mr(px(stroke::HAIRLINE))
        .text_size(px(text::READING))
        .line_height(px(text::LINE_CONTROL))
        .text_color(palette().line_strong)
        .child(chrome::BREADCRUMB_SEPARATOR)
}

pub(super) fn heading(title: &SharedString) -> Stateful<Div> {
    labelled_as(div().id("title"), Role::Heading, title.clone())
        .relative()
        .min_w_0()
        .truncate()
        .text_size(px(text::READING))
        .line_height(px(text::LINE_CONTROL))
        .font_weight(theme::MEDIUM)
        .text_color(palette().text)
        .children(snapshot::control("title", title, true))
        .child(title.clone())
}
