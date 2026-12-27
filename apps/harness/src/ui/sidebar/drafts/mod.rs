use gpui::{AnyElement, ClickEvent, Context, Div, Stateful, WeakEntity, prelude::*};
use ui_kit_gpui::glyph;
use ui_kit_gpui::menu::MenuItem;
use ui_kit_gpui::theme::palette;

use super::menu::sending;
use super::menu::threads::{Stands, move_to, move_under, rename};
use super::model::{GroupName, Row};
use super::state_slot::{hover_button, slot};
use super::{Sidebar, SidebarEvent, Spot};

pub(super) const WORD: &str = "Draft";
const DISCARD: &str = "Discard draft";

pub(super) fn word() -> AnyElement {
    slot()
        .text_color(palette().text_dim)
        .child(WORD)
        .into_any_element()
}

pub(super) fn discard_button(row: &Row, cx: &mut Context<Sidebar>) -> Stateful<Div> {
    let id = row.id;
    hover_button(row, "discard", glyph::X, DISCARD, None, cx).on_click(cx.listener(
        move |sidebar, event: &ClickEvent, _, cx| {
            cx.stop_propagation();
            if event.click_count() == 1 {
                sidebar.move_cursor(Spot::Thread(id), cx);
                cx.emit(SidebarEvent::Remove(id));
            }
        },
    ))
}

pub(super) fn of_draft(
    row: &Row,
    stands: &Stands,
    groups: &[GroupName],
    sidebar: &WeakEntity<Sidebar>,
) -> Vec<MenuItem> {
    let id = row.id;
    let discard = if stands.asks {
        "Discard draft…"
    } else {
        DISCARD
    };
    vec![
        rename(id, sidebar),
        move_to(id, stands, groups, sidebar),
        move_under(id, stands, sidebar),
        sending(discard, true, sidebar, move || SidebarEvent::Remove(id)).destructive(),
    ]
}
