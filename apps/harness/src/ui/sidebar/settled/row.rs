use gpui::{AnyElement, Context, Role, Window, div, prelude::*, px};
use ui_kit_gpui::snapshot;
use ui_kit_gpui::theme::{DISABLED_ALPHA, palette, text};
use ui_kit_gpui::widgets::tip_above;

use super::super::lines::{ROW_PAD, SETTLED_HEIGHT, SIDE_MARGIN};
use super::super::model::{Mark, Row};
use super::super::row::{BETWEEN, EDGE, Look, SLOT_GAP, frame, opening, title, with_menu};
use super::super::{Sidebar, Spot, state_slot};

const PLACE_LINE: f32 = 16.0;

pub fn settled_thread(
    row: &Row,
    look: &Look,
    window: &mut Window,
    cx: &mut Context<Sidebar>,
) -> AnyElement {
    let id = row.id;
    let is_active = look.active == Some(id);
    let is_current = look.current == Some(Spot::Thread(id));
    let is_lit = is_active || is_current || row.mark != Mark::None;
    let names = [row.folder.clone(), row.group.clone()];
    let names: Vec<_> = names.into_iter().flatten().collect();
    let place = div()
        .truncate()
        .text_size(px(text::SMALL))
        .line_height(px(PLACE_LINE))
        .text_color(palette().text_dim)
        .child(names.join(" · "));
    let told = div()
        .flex_1()
        .min_w_0()
        .flex()
        .flex_col()
        .child(title(row, is_lit))
        .child(place);
    let lines = div()
        .size_full()
        .min_w_0()
        .flex()
        .items_center()
        .gap(px(SLOT_GAP))
        .px(px(ROW_PAD - EDGE))
        .when(row.unavailable.is_some(), |d| d.opacity(DISABLED_ALPHA))
        .child(told)
        .child(state_slot::ending(row, look, window, cx));
    let all: Vec<_> = std::iter::once(row.agent.clone()).chain(names).collect();
    let label = std::iter::once(row.title.as_ref())
        .chain(all.iter().map(AsRef::as_ref))
        .chain(row.mark.label())
        .collect::<Vec<&str>>()
        .join(", ");
    let told = format!(
        "{} · {}",
        row.unavailable.clone().unwrap_or(row.title.clone()),
        all.join(" · ")
    );
    let shell = div()
        .id(("settled-thread", id.0))
        .group(state_slot::ROW_GROUP)
        .w_full()
        .h(px(SETTLED_HEIGHT))
        .px(px(SIDE_MARGIN))
        .pb(px(BETWEEN))
        .child(frame(lines, is_active, is_current, look.has_ring));
    let shell = opening(with_menu(shell, Spot::Thread(id), cx), id, cx);
    tip_above(shell, told)
        .children(snapshot::control("thread", &label, true))
        .role(Role::TreeItem)
        .aria_label(label)
        .aria_level(1)
        .aria_selected(is_active)
        .into_any_element()
}
