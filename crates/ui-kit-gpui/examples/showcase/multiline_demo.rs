use gpui::{AnyElement, App, AppContext, Entity, div, prelude::*, px};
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

pub fn notes_block(field: &Entity<TextField>) -> AnyElement {
    block(
        "Multi-line text field",
        Some("TextField::multiline(2, 6): Enter adds a line, long lines wrap, the field grows to 6 lines and then scrolls"),
        labelled_item("multiline(2, 6)", div().w(px(360.0)).child(field.clone())),
    )
    .into_any_element()
}
