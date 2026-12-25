use gpui::{
    AnyElement, App, Div, ElementId, MouseButton, Rgba, Role, SharedString, Stateful, div,
    prelude::*, px, transparent_black,
};

use crate::focus::{self, Kind};
use crate::glyph;
use crate::icons;
use crate::snapshot;
use crate::tabs::{
    OnIndex, OnMenu, PIN, TAB_BUTTON, TAB_DIRTY_DOT, TAB_GAP, TAB_GLYPH, TAB_HEIGHT, TAB_MAX_WIDTH,
    TAB_MIN_WIDTH, TAB_PAD_LEFT, TAB_PAD_RIGHT, TAB_SPACING, TALL_DETAIL_MAX, TALL_TAB_HEIGHT,
    TALL_TAB_PAD, Tab, TabSize,
};
use crate::tabs_drag::{OnReorder, Target};
use crate::theme::{self, palette, radius, text};
use crate::widgets::tip;

const GROUP: &str = "kit-tab";

#[derive(Default)]
pub(crate) struct Handlers {
    pub select: Option<OnIndex>,
    pub close: Option<OnIndex>,
    pub unpin: Option<OnIndex>,
    pub double_click: Option<OnIndex>,
    pub context_menu: Option<OnMenu>,
    pub reorder: Option<OnReorder>,
}

pub(crate) fn tab(
    index: usize,
    t: Tab,
    active: bool,
    size: TabSize,
    h: &Handlers,
    drag: Option<&Target>,
    cx: &App,
) -> Stateful<Div> {
    let p = palette();
    let is_tall = size == TabSize::Tall;
    let radius = if is_tall { radius::BUTTON } else { radius::ROW };
    let covers_end = is_tall && !t.pinned && !t.dirty;
    let end = slot(index, &t, active && !is_tall, h, cx);
    let end = if covers_end {
        let fill = if active { p.raised } else { p.control_hover };
        covering(end, fill)
    } else {
        end
    };
    let title = div()
        .min_w_0()
        .truncate()
        .when(t.preview, |d| d.italic())
        .child(t.title.clone());
    let detail = t.detail.clone().map(|d| {
        div()
            .min_w_0()
            .when(is_tall, |d| d.flex_none().max_w(px(TALL_DETAIL_MAX)))
            .truncate()
            .font_weight(theme::REGULAR)
            .text_color(p.text_dim)
            .child(d)
    });
    let place = div()
        .id(ElementId::Name(t.key.clone()))
        .flex()
        .flex_none()
        .items_center()
        .h_full()
        .pr(px(TAB_SPACING));
    let el = div()
        .id("tab")
        .group(GROUP)
        .role(Role::Tab)
        .aria_label(t.title.clone())
        .aria_selected(active)
        .flex()
        .flex_none()
        .items_center()
        .gap(px(TAB_GAP))
        .h(px(TAB_HEIGHT))
        .max_w(px(TAB_MAX_WIDTH))
        .pl(px(TAB_PAD_LEFT))
        .pr(px(TAB_PAD_RIGHT))
        .rounded(px(radius))
        .text_size(px(text::SMALL))
        .line_height(px(text::LINE_SMALL))
        .when(is_tall, |d| {
            d.h(px(TALL_TAB_HEIGHT))
                .pl(px(TALL_TAB_PAD))
                .pr(px(if covers_end { TALL_TAB_PAD } else { TAB_GAP }))
                .text_size(px(text::CONTROL))
                .line_height(px(text::LINE_CONTROL))
        })
        .relative()
        .font_weight(theme::MEDIUM)
        .whitespace_nowrap()
        .cursor_pointer()
        .children(snapshot::control("tab", &t.title, true))
        .children(t.icon.clone().map(icons::picture))
        .child(title)
        .children(detail)
        .when(!covers_end, |d| d.child(div().flex_1()))
        .child(end)
        .hoverable_tooltip(tip(t.tooltip.clone()));
    let el = focus::control(el, Kind::Button, true, radius, 0.0).min_w(px(TAB_MIN_WIDTH));
    let el = if active {
        el.bg(p.raised).text_color(p.text_strong)
    } else {
        el.text_color(p.text_dim)
            .hover(move |s| s.bg(p.control_hover).text_color(p.text))
    };
    let (select, double) = (h.select.clone(), h.double_click.clone());
    let el = el.on_click(move |e, window, cx| {
        let f = if e.click_count() == 2 {
            double.as_ref()
        } else {
            select.as_ref()
        };
        if let Some(f) = f {
            f(index, window, cx);
        }
    });
    let el = match h.close.clone() {
        Some(close) => el.on_aux_click(move |e, window, cx| {
            if e.is_middle_click() {
                close(index, window, cx);
            }
        }),
        None => el,
    };
    let el = match h.context_menu.clone() {
        Some(menu) => el.on_mouse_down(MouseButton::Right, move |e, window, cx| {
            menu(index, e.position, window, cx);
        }),
        None => el,
    };
    match drag {
        Some(d) => d.drop_zone(place.child(d.source(el, index, t.title)), index, false),
        None => place.child(el),
    }
}

fn covering(slot: AnyElement, fill: Rgba) -> AnyElement {
    div()
        .absolute()
        .top_0()
        .right(px(TAB_GAP))
        .h_full()
        .flex()
        .items_center()
        .pl(px(TAB_GAP))
        .group_hover(GROUP, move |s| s.bg(fill))
        .child(slot)
        .into_any_element()
}

fn slot(index: usize, t: &Tab, active: bool, h: &Handlers, cx: &App) -> AnyElement {
    let p = palette();
    let (id, mark, label, action) = if t.pinned {
        ("unpin", PIN, "Unpin", h.unpin.clone())
    } else {
        ("close", glyph::X, "Close", h.close.clone())
    };
    let shown_at_rest = !t.dirty && (t.pinned || active);
    let dot = t.dirty.then(|| {
        div()
            .size(px(TAB_DIRTY_DOT))
            .rounded_full()
            .bg(p.text)
            .group_hover(GROUP, |s| s.bg(transparent_black()))
    });
    let button = div()
        .id(id)
        .absolute()
        .inset_0()
        .flex()
        .items_center()
        .justify_center()
        .rounded(px(radius::MARK))
        .font_family(theme::fonts(cx).icons.clone())
        .text_size(px(TAB_GLYPH))
        .line_height(px(TAB_GLYPH))
        .child(SharedString::from(mark.to_string()))
        .when(!shown_at_rest, |b| {
            b.text_color(transparent_black())
                .group_hover(GROUP, move |s| s.text_color(p.text))
        })
        .hover(move |s| s.bg(p.control_active).text_color(p.text_strong))
        .hoverable_tooltip(tip(label))
        .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
        .on_click(move |_, window, cx| {
            cx.stop_propagation();
            if let Some(f) = action.as_ref() {
                f(index, window, cx);
            }
        });
    div()
        .relative()
        .flex()
        .flex_none()
        .items_center()
        .justify_center()
        .size(px(TAB_BUTTON))
        .children(dot)
        .child(button)
        .into_any_element()
}
