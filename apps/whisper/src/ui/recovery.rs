use gpui::{
    AnyElement, App, ClickEvent, Entity, IntoElement, ParentElement, SharedString, Styled, div,
    prelude::*, px,
};
use ui_kit_gpui::inspect::InspectExt;
use ui_kit_gpui::theme::{STRONG, palette, radius, space, text};
use ui_kit_gpui::widgets::{button, primary_button};

use crate::model::{AppModel, UiCommand};

const GAP: f32 = 10.0;

fn emitting(
    model: &Entity<AppModel>,
    command: UiCommand,
) -> impl Fn(&ClickEvent, &mut gpui::Window, &mut App) + 'static {
    let model = model.clone();
    move |_, _, cx| model.update(cx, |_, cx| cx.emit(command.clone()))
}

pub fn panel(text: &str, reason: &str, model: &Entity<AppModel>, _cx: &App) -> AnyElement {
    let p = palette();
    let body = div()
        .id("recovery-text")
        .flex_1()
        .min_h_0()
        .overflow_y_scroll()
        .p(px(space::ITEM_X))
        .rounded(px(radius::FIELD))
        .border_1()
        .border_color(p.control_line)
        .bg(p.control)
        .text_color(p.text_strong)
        .child(SharedString::from(text.to_owned()));
    let actions = div()
        .flex()
        .justify_end()
        .gap(px(space::ITEM_X))
        .child(
            button("recovery-dismiss", "Dismiss", true)
                .on_click(emitting(model, UiCommand::DismissRecovery)),
        )
        .child(
            primary_button("recovery-copy", "Copy text", p.accent, true)
                .on_click(emitting(model, UiCommand::CopyRecovery)),
        );
    div()
        .size_full()
        .text_size(px(text::BODY))
        .line_height(px(text::LINE_BODY))
        .flex()
        .flex_col()
        .gap(px(GAP))
        .child(
            div()
                .flex()
                .flex_col()
                .gap(px(2.0))
                .child(
                    div()
                        .font_weight(STRONG)
                        .text_color(p.text_strong)
                        .child("Text not pasted"),
                )
                .child(
                    div()
                        .text_size(px(text::SMALL))
                        .text_color(p.text_dim)
                        .child(SharedString::from(reason.to_owned())),
                ),
        )
        .child(body.inspect_as("text"))
        .child(actions.inspect_as("actions"))
        .into_any_element()
}
