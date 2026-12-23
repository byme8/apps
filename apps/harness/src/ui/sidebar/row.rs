use gpui::{
    AnyElement, ClickEvent, Context, Div, FontWeight, MouseButton, MouseDownEvent, Role, Stateful,
    Window, div, prelude::*, px, transparent_black,
};
use ui_kit_gpui::focus::RING_WIDTH;
use ui_kit_gpui::theme::{self, DISABLED_ALPHA, ModeKind, palette, radius, text};
use ui_kit_gpui::widgets::tip;
use ui_kit_gpui::{elevation, snapshot};

use super::lines::{ROW_PAD, SIDE_MARGIN, THREAD_HEIGHT};
use super::model::{Mark, Row};
use super::{Sidebar, Spot, state_slot};
use crate::thread::ThreadId;

pub(super) const TITLE_LINE: f32 = 20.0;
const BETWEEN: f32 = 1.0;
const EDGE: f32 = 1.0;
const SLOT_GAP: f32 = 10.0;
const INDENT: f32 = 36.0;
const QUIET_ALPHA: f32 = 0.75;

pub(super) struct Look {
    pub current: Option<Spot>,
    pub active: Option<ThreadId>,
    pub has_ring: bool,
    pub now: f64,
    pub clock: u64,
}

pub(super) fn with_menu(
    row: Stateful<Div>,
    spot: Spot,
    cx: &mut Context<Sidebar>,
) -> Stateful<Div> {
    row.on_mouse_down(
        MouseButton::Right,
        cx.listener(move |sidebar, event: &MouseDownEvent, window, cx| {
            window.prevent_default();
            window.focus(&sidebar.focus, cx);
            sidebar.open_menu(spot.clone(), event.position, window, cx);
        }),
    )
}

fn dressed(row: Div, is_active: bool, is_current: bool) -> Div {
    let p = palette();
    if is_current {
        return row.bg(p.select);
    }
    if !is_active {
        return row.hover(move |s| s.bg(p.control_hover));
    }
    match theme::mode() {
        ModeKind::Dark => row.bg(p.select),
        ModeKind::Light => row
            .bg(p.popover)
            .border_color(p.line)
            .shadow(elevation::control()),
    }
}

fn ring() -> Div {
    div()
        .absolute()
        .inset_0()
        .rounded(px(radius::ROW))
        .border(px(RING_WIDTH))
        .border_color(palette().primary)
}

pub(super) fn thread(
    row: &Row,
    look: &Look,
    window: &mut Window,
    cx: &mut Context<Sidebar>,
) -> AnyElement {
    let p = palette();
    let id = row.id;
    let is_active = look.active == Some(id);
    let is_current = look.current == Some(Spot::Thread(id));
    let is_lit = is_active || is_current || row.mark != Mark::None;
    let mut quiet = p.text;
    quiet.a = QUIET_ALPHA;
    let title = div()
        .flex_1()
        .min_w_0()
        .truncate()
        .text_size(px(text::READING))
        .line_height(px(TITLE_LINE))
        .font_weight(if is_lit {
            theme::MEDIUM
        } else {
            FontWeight::NORMAL
        })
        .text_color(if is_lit { p.text } else { quiet })
        .child(row.title.clone());
    let lines = div()
        .size_full()
        .min_w_0()
        .flex()
        .items_center()
        .gap(px(SLOT_GAP))
        .pl(px(INDENT - EDGE))
        .pr(px(ROW_PAD - EDGE))
        .when(row.unavailable.is_some(), |d| d.opacity(DISABLED_ALPHA))
        .child(title)
        .children(state_slot::of_thread(row, look, window, cx));
    let content = div()
        .relative()
        .size_full()
        .min_w_0()
        .rounded(px(radius::ROW))
        .border(px(EDGE))
        .border_color(transparent_black())
        .child(lines);
    let content = dressed(content, is_active, is_current)
        .when(is_current && look.has_ring, |d| d.child(ring()));
    let place = match row.folder.clone() {
        Some(folder) => format!("{}, {folder}", row.agent),
        None => row.agent.to_string(),
    };
    let label = match row.mark.label() {
        Some(mark) => format!("{}, {place}, {mark}", row.title),
        None => format!("{}, {place}", row.title),
    };
    let told = format!(
        "{} · {}",
        row.unavailable.clone().unwrap_or(row.title.clone()),
        place.replace(", ", " · ")
    );
    let shell = div()
        .id(("thread", id.0))
        .w_full()
        .h(px(THREAD_HEIGHT))
        .px(px(SIDE_MARGIN))
        .pb(px(BETWEEN))
        .child(content);
    with_menu(shell, Spot::Thread(id), cx)
        .relative()
        .children(snapshot::control("thread", &label, true))
        .role(Role::TreeItem)
        .aria_label(label)
        .aria_selected(is_active)
        .cursor_pointer()
        .tooltip(tip(told))
        .on_click(cx.listener(
            move |sidebar, event: &ClickEvent, _, cx| match event.click_count() {
                1 => sidebar.open_thread(id, false, cx),
                2 => sidebar.open_thread(id, true, cx),
                _ => {}
            },
        ))
        .into_any_element()
}
