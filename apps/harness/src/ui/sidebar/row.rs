use gpui::{
    AnyElement, ClickEvent, Context, Div, FontWeight, MouseButton, MouseDownEvent, Role, Stateful,
    Window, div, prelude::*, px, transparent_black,
};
use ui_kit_gpui::focus::RING_WIDTH;
use ui_kit_gpui::theme::{self, DISABLED_ALPHA, ModeKind, palette, radius, text};
use ui_kit_gpui::widgets::tip_above;
use ui_kit_gpui::{elevation, snapshot};

use super::lines::{ROW_PAD, SIDE_MARGIN, THREAD_HEIGHT};
use super::model::{Mark, Row};
use super::tree::dragging::{self, Landing};
use super::tree::folding;
use super::{Opening, Sidebar, Spot, drafts, state_slot, tree};
use crate::thread::ThreadId;

pub(super) const TITLE_LINE: f32 = 20.0;
pub(super) const BETWEEN: f32 = 1.0;
pub(super) const EDGE: f32 = 1.0;
pub(super) const SLOT_GAP: f32 = 10.0;
const LEAST_TITLE: f32 = 64.0;
const QUIET_ALPHA: f32 = 0.75;

pub(super) struct Look {
    pub current: Option<Spot>,
    pub active: Option<ThreadId>,
    pub can_drag: bool,
    pub is_settled: bool,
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

pub(super) fn title(row: &Row, is_lit: bool) -> Div {
    let p = palette();
    let mut quiet = p.text;
    quiet.a = QUIET_ALPHA;
    div()
        .truncate()
        .text_size(px(text::READING))
        .line_height(px(TITLE_LINE))
        .font_weight(if is_lit {
            theme::MEDIUM
        } else {
            FontWeight::NORMAL
        })
        .text_color(if is_lit { p.text } else { quiet })
        .child(row.title.clone())
}

pub(super) fn frame(lines: Div, is_active: bool, is_current: bool, has_ring: bool) -> Div {
    let content = div()
        .relative()
        .size_full()
        .min_w_0()
        .rounded(px(radius::ROW))
        .border(px(EDGE))
        .border_color(transparent_black())
        .child(lines);
    dressed(content, is_active, is_current)
        .when(is_current && has_ring, |d| d.child(ring(radius::ROW)))
}

pub(super) fn opening(
    row: Stateful<Div>,
    id: ThreadId,
    cx: &mut Context<Sidebar>,
) -> Stateful<Div> {
    row.cursor_pointer()
        .on_click(cx.listener(
            move |sidebar, event: &ClickEvent, _, cx| match event.click_count() {
                1 => sidebar.open_thread(id, Opening::Click, cx),
                2 => sidebar.open_thread(id, Opening::Enter, cx),
                _ => {}
            },
        ))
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

pub(super) fn ring(corner: f32) -> Div {
    div()
        .absolute()
        .inset_0()
        .rounded(px(corner))
        .border(px(RING_WIDTH))
        .border_color(palette().primary)
}

pub(super) fn thread(
    row: &Row,
    look: &Look,
    landing: Landing,
    window: &mut Window,
    cx: &mut Context<Sidebar>,
) -> AnyElement {
    let id = row.id;
    let is_active = look.active == Some(id);
    let is_current = look.current == Some(Spot::Thread(id));
    let mark = row.shown_mark();
    let is_lit = is_active || is_current || mark != Mark::None;
    let title = title(row, is_lit).flex_1().min_w(px(LEAST_TITLE));
    let lines = div()
        .relative()
        .size_full()
        .min_w_0()
        .flex()
        .items_center()
        .gap(px(SLOT_GAP))
        .pl(px(tree::indent(row.level) - EDGE))
        .pr(px(ROW_PAD - EDGE))
        .when(row.unavailable.is_some(), |d| d.opacity(DISABLED_ALPHA))
        .children(folding::chevron(row, cx))
        .child(title)
        .child(state_slot::ending(row, look, window, cx));
    let content = frame(lines, is_active, is_current, look.has_ring);
    let content = dragging::receiving(content, radius::ROW, landing, cx);
    let place = match row.folder.clone() {
        Some(folder) => format!("{}, {folder}", row.agent),
        None => row.agent.to_string(),
    };
    let folded = row
        .is_folded()
        .then(|| format!(", folded, {} below", row.below));
    let folded = folded.unwrap_or_default();
    let draft = row.is_draft.then_some(drafts::WORD);
    let label = [draft, mark.label()]
        .into_iter()
        .flatten()
        .fold(format!("{}, {place}{folded}", row.title), |label, state| {
            format!("{label}, {state}")
        });
    let told = format!(
        "{} · {}",
        row.unavailable.clone().unwrap_or(row.title.clone()),
        place.replace(", ", " · ")
    );
    let shell = div()
        .id(("thread", id.0))
        .group(state_slot::ROW_GROUP)
        .w_full()
        .h(px(THREAD_HEIGHT))
        .px(px(SIDE_MARGIN))
        .pb(px(BETWEEN))
        .child(content);
    let shell = if look.can_drag {
        dragging::source(shell, row, cx)
    } else {
        shell
    };
    let shell = opening(with_menu(shell, Spot::Thread(id), cx), id, cx);
    shell
        .relative()
        .children(snapshot::control("thread", &label, true))
        .role(Role::TreeItem)
        .aria_label(label)
        .aria_level(row.level + 2)
        .aria_selected(is_active)
        .when(row.below > 0, |d| d.aria_expanded(!row.is_folded()))
        .when(!cx.has_active_drag(), |row| tip_above(row, told))
        .into_any_element()
}
