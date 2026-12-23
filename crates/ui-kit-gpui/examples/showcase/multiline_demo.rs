use gpui::{AnyElement, App, AppContext, Entity, Window, div, prelude::*, px};
use ui_kit_gpui::text_field::TextField;

use crate::page::{block, labelled_item};

pub fn notes(cx: &mut App) -> Entity<TextField> {
    cx.new(|cx| {
        TextField::new(cx)
            .multiline(2, 6)
            .with_placeholder("Notes (Enter for a new line)")
            .with_label("Notes")
            .with_text("Take 3 is the keeper.\nThe second chorus drifts sharp; fix it in the mix rather than retracking, since the energy of that take is worth keeping.")
    })
}

#[derive(IntoElement)]
struct MessageField;

impl RenderOnce for MessageField {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        window.use_keyed_state("message-field", cx, |_, cx| {
            TextField::new(cx)
                .multiline(1, 8)
                .submit_on_enter()
                .with_placeholder("Message (Shift+Enter for a new line)")
                .with_label("Message")
        })
    }
}

#[derive(IntoElement)]
struct ReadingField;

impl RenderOnce for ReadingField {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        window.use_keyed_state("reading-field", cx, |_, cx| {
            TextField::new(cx)
                .multiline(2, 10)
                .reading()
                .with_label("Reading size")
                .with_text("The size of the text around it.\nSelect these lines with the mouse.")
        })
    }
}

pub fn notes_block(field: &Entity<TextField>) -> AnyElement {
    let column = |content: AnyElement| div().w(px(360.0)).child(content);
    block(
        "Multi-line text field",
        Some("TextField::multiline(2, 6): Enter adds a line, long lines wrap, the field grows to 6 lines and then scrolls"),
        div()
            .flex()
            .flex_wrap()
            .items_start()
            .gap(px(20.0))
            .child(labelled_item(
                "multiline(2, 6)",
                column(field.clone().into_any_element()),
            ))
            .child(labelled_item(
                "multiline(1, 8).submit_on_enter(): Enter submits, Shift+Enter adds a line",
                column(MessageField.into_any_element()),
            ))
            .child(labelled_item(
                "multiline(2, 10).reading(): 14 / 22.75 text",
                column(ReadingField.into_any_element()),
            )),
    )
    .into_any_element()
}
