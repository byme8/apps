use gpui::{Context, SharedString, div, prelude::*, px};
use ui_kit_gpui::glyph;
use ui_kit_gpui::theme::{palette, text};

use super::view::{name, row};
use super::{Details, DetailsEvent};
use crate::store::record::GroupId;
use crate::ui::pressable::pressable;

pub struct OfGroup {
    pub id: GroupId,
    pub name: SharedString,
    pub has_notes: bool,
}

pub fn group_notes_row(group: &OfGroup, cx: &mut Context<Details>) -> impl IntoElement + use<> {
    let id = group.id;
    let label = format!("Notes of \u{201C}{}\u{201D}", group.name);
    let none = (!group.has_notes).then(|| {
        div()
            .flex_none()
            .text_size(px(text::SMALL))
            .text_color(palette().text_dim)
            .child("None")
    });
    pressable(
        row(glyph::LIST, cx).id("details-group-notes"),
        label.clone(),
    )
    .hover(|s| s.bg(palette().raised_hover))
    .child(name(label))
    .children(none)
    .on_click(cx.listener(move |_, _, _, cx| cx.emit(DetailsEvent::Notes(id))))
}
