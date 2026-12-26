use gpui::{AnyElement, Context, SharedString, prelude::*};
use ui_kit_gpui::glyph;
use ui_kit_gpui::theme::palette;

use super::view::{name, row};
use super::{Details, DetailsEvent};
use crate::thread::ThreadId;
use crate::ui::pressable::pressable;

pub struct StartedBy {
    pub title: SharedString,
    pub thread: Option<ThreadId>,
}

pub fn started_by_row(started_by: &StartedBy, cx: &mut Context<Details>) -> AnyElement {
    let label = format!("Started by \u{201C}{}\u{201D}", started_by.title);
    let row = row(glyph::ARROW_BEND_UP_RIGHT, cx);
    let Some(thread) = started_by.thread else {
        return row.child(name(label)).into_any_element();
    };
    pressable(row.id("details-started-by"), label.clone())
        .hover(|s| s.bg(palette().raised_hover))
        .child(name(label))
        .on_click(cx.listener(move |_, _, _, cx| cx.emit(DetailsEvent::Open(thread))))
        .into_any_element()
}
