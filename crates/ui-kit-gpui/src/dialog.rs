use gpui::{
    Anchor, App, Bounds, Div, ElementId, Hsla, Pixels, Role, ScrollHandle, SharedString, Size,
    Stateful, Toggled, Window, anchored, canvas, div, point, prelude::*, px,
};

use std::cell::Cell;
use std::sync::Arc;

use crate::elevation;
use crate::focus::{self, Kind};
pub use crate::focus::{SelectRadio, on_select, radio_group};
use crate::icons;
use crate::motion::ease;
pub use crate::path_fit::path_text;
use crate::scrollbar::scrollbar;
use crate::theme::{self, palette, radius, space, stroke, text};

pub const FADE: f64 = 0.20;
pub const LIST_MAX_HEIGHT: f32 = 240.0;
pub const LIST_ROW_HEIGHT: f32 = 22.0;
pub const POPOVER_GAP: f32 = 4.0;
const CHECK_BOX: f32 = 16.0;
const RADIO_DOT: f32 = 6.0;
const TITLE_LINE: f32 = text::HEADING;
const SUBTITLE_GAP: f32 = 4.0;
const WARNING_LINE_GAP: f32 = 3.0;
const WARNING_GAP: f32 = 4.0;
const TOGGLE_GAP: f32 = 6.0;
const TOGGLE_PAD_X: f32 = 4.0;
const TOGGLE_PAD_Y: f32 = 2.0;
const ACTIONS_GAP: f32 = 14.0;

pub fn fade_in(opened: &mut Option<f64>, open: bool, now: f64, window: &mut Window) -> f32 {
    if !open {
        *opened = None;
        return 0.0;
    }
    let alpha = ease(now - *opened.get_or_insert(now), FADE);
    if alpha < 1.0 {
        window.request_animation_frame();
    }
    alpha
}

pub fn panel() -> Div {
    let p = palette();
    div()
        .occlude()
        .flex()
        .flex_col()
        .bg(p.panel)
        .border_1()
        .border_color(p.line)
        .rounded(px(radius::DIALOG))
        .shadow(elevation::dialog())
        .p(px(space::DIALOG_PAD))
        .max_w_full()
        .max_h_full()
        .min_h_0()
}

pub fn popover_panel() -> Div {
    panel()
        .w(px(space::POPOVER_WIDTH))
        .p(px(space::POPOVER_PAD))
        .border_color(crate::menu::edge())
        .shadow(elevation::menu())
}

pub fn confirm_panel(id: impl Into<ElementId>, title: impl Into<SharedString>) -> Stateful<Div> {
    let title = title.into();
    panel()
        .w(px(space::DIALOG_WIDTH + 2.0 * space::DIALOG_PAD))
        .id(id)
        .role(Role::Dialog)
        .aria_label(title.clone())
        .child(
            div()
                .flex_none()
                .text_size(px(text::HEADING))
                .line_height(px(TITLE_LINE))
                .font_weight(theme::STRONG)
                .text_color(palette().text_strong)
                .child(title),
        )
}

pub fn subtitle(line: impl Into<SharedString>) -> Div {
    div()
        .flex_none()
        .mt(px(SUBTITLE_GAP))
        .text_color(palette().text_dim)
        .child(line.into())
}

pub fn body(id: impl Into<ElementId>, scroll: &ScrollHandle, content: impl IntoElement) -> Div {
    let id = id.into();
    let bar = scrollbar(
        ElementId::NamedChild(Arc::new(id.clone()), "bar".into()),
        scroll.clone(),
    );
    div()
        .relative()
        .flex()
        .flex_col()
        .flex_auto()
        .min_h_0()
        .child(
            div()
                .id(id)
                .flex()
                .flex_col()
                .flex_auto()
                .min_h_0()
                .overflow_y_scroll()
                .track_scroll(scroll)
                .child(content),
        )
        .child(bar)
}

pub fn item_list(
    id: impl Into<ElementId>,
    items: impl IntoIterator<Item = (String, String)>,
) -> Div {
    capped_list(id, items, LIST_MAX_HEIGHT, None)
}

pub fn item_list_rows(
    id: impl Into<ElementId>,
    items: impl IntoIterator<Item = (String, String)>,
    max_rows: usize,
) -> Div {
    capped_list(id, items, LIST_ROW_HEIGHT * max_rows as f32, None)
}

pub fn item_list_rows_scrolled(
    id: impl Into<ElementId>,
    items: impl IntoIterator<Item = (String, String)>,
    max_rows: usize,
    scroll: &ScrollHandle,
) -> Div {
    capped_list(id, items, LIST_ROW_HEIGHT * max_rows as f32, Some(scroll))
}

fn capped_list(
    id: impl Into<ElementId>,
    items: impl IntoIterator<Item = (String, String)>,
    max_height: f32,
    scroll: Option<&ScrollHandle>,
) -> Div {
    let p = palette();
    let id = id.into();
    let bar = scroll.map(|s| {
        scrollbar(
            ElementId::NamedChild(Arc::new(id.clone()), "bar".into()),
            s.clone(),
        )
    });
    let mut rows = div()
        .id(id)
        .flex()
        .flex_col()
        .max_h(px(max_height))
        .overflow_y_scroll()
        .when_some(scroll, |rows, s| rows.track_scroll(s));
    for (i, (path, size)) in items.into_iter().enumerate() {
        rows = rows.child(
            div()
                .flex()
                .flex_none()
                .items_center()
                .justify_between()
                .gap(px(space::ITEM_X))
                .h(px(LIST_ROW_HEIGHT))
                .child(path_text(ElementId::NamedInteger("item".into(), i as u64), path).flex_1())
                .child(div().flex_none().text_color(p.text_dim).child(size)),
        );
    }
    div()
        .my(px(space::INSET_PAD))
        .px(px(space::INSET_PAD))
        .py(px(space::INSET_PAD_Y))
        .rounded(px(radius::INSET))
        .bg(p.canvas)
        .child(div().relative().child(rows).children(bar))
}

pub fn warning(lead: impl Into<SharedString>, paths: impl IntoIterator<Item = String>) -> Div {
    let p = palette();
    let mut block = div()
        .flex()
        .flex_col()
        .gap(px(WARNING_LINE_GAP))
        .mb(px(WARNING_GAP))
        .child(div().text_color(p.danger).child(lead.into()));
    for (i, path) in paths.into_iter().enumerate() {
        block = block.child(
            path_text(
                ElementId::NamedInteger("warning-path".into(), i as u64),
                path,
            )
            .text_color(p.danger_text),
        );
    }
    block
}

pub fn checkbox(
    id: impl Into<SharedString>,
    label: impl Into<SharedString>,
    checked: bool,
) -> Stateful<Div> {
    checkbox_enabled(id, label, checked, true)
}

pub fn checkbox_enabled(
    id: impl Into<SharedString>,
    label: impl Into<SharedString>,
    checked: bool,
    enabled: bool,
) -> Stateful<Div> {
    let tick = canvas(
        |_, _, _| (),
        move |bounds, (), window, _| {
            if checked {
                icons::paint_tick(window, bounds.center(), palette().on_fill);
            }
        },
    )
    .size_full();
    toggle_row(
        id.into(),
        label.into(),
        Role::CheckBox,
        checked,
        enabled,
        radius::MARK,
        tick,
    )
}

pub fn radio(
    id: impl Into<SharedString>,
    label: impl Into<SharedString>,
    selected: bool,
) -> Stateful<Div> {
    radio_enabled(id, label, selected, true)
}

pub fn radio_enabled(
    id: impl Into<SharedString>,
    label: impl Into<SharedString>,
    selected: bool,
    enabled: bool,
) -> Stateful<Div> {
    let dot = div()
        .size_full()
        .flex()
        .items_center()
        .justify_center()
        .when(selected, |d| {
            d.child(
                div()
                    .size(px(RADIO_DOT))
                    .rounded_full()
                    .bg(palette().on_fill),
            )
        });
    toggle_row(
        id.into(),
        label.into(),
        Role::RadioButton,
        selected,
        enabled,
        CHECK_BOX / 2.0,
        dot,
    )
}

fn toggle_row(
    group: SharedString,
    label: SharedString,
    role: Role,
    on: bool,
    enabled: bool,
    mark_radius: f32,
    mark: impl IntoElement,
) -> Stateful<Div> {
    let p = palette();
    let kind = if role == Role::RadioButton {
        Kind::Radio
    } else {
        Kind::Checkbox
    };
    let row = div()
        .id(ElementId::Name(group.clone()))
        .role(role)
        .aria_label(label.clone())
        .aria_toggled(if on { Toggled::True } else { Toggled::False })
        .flex()
        .items_center()
        .gap(px(TOGGLE_GAP))
        .py(px(TOGGLE_PAD_Y))
        .px(px(TOGGLE_PAD_X))
        .ml(px(-(TOGGLE_PAD_X + stroke::HAIRLINE)))
        .rounded(px(radius::BUTTON))
        .border_1()
        .border_color(theme::tint(p.line_strong, 0.0))
        .group(group.clone());
    let mut box_ = div()
        .id("mark")
        .flex_none()
        .size(px(CHECK_BOX))
        .rounded(px(mark_radius))
        .border_1()
        .border_color(if on { p.primary } else { p.control_line })
        .bg(if on { p.primary } else { p.control })
        .child(mark);
    let mut text = div().text_color(p.text).child(label);
    if enabled && !on {
        box_ = box_
            .group_hover(group.clone(), move |s| s.bg(p.control_hover))
            .group_active(group.clone(), move |s| s.bg(p.raised_hover));
    }
    if enabled {
        text = text.group_hover(group, move |s| s.text_color(p.text_strong));
    }
    let row = focus::control(row, kind, enabled, radius::BUTTON, stroke::HAIRLINE)
        .child(box_)
        .child(text);
    if enabled {
        row.cursor_pointer()
    } else {
        row.opacity(theme::DISABLED_ALPHA)
            .child(div().absolute().inset_0().occlude())
    }
}

pub fn actions() -> Div {
    div()
        .flex_none()
        .mt(px(ACTIONS_GAP))
        .flex()
        .justify_end()
        .gap(px(space::ITEM_X))
}

const FIT_TOLERANCE: f32 = 0.5;

struct PopoverFit {
    below: bool,
    max_height: Pixels,
}

fn popover_fit(target: Bounds<Pixels>, viewport: Size<Pixels>, shown: Pixels) -> PopoverFit {
    let margin = px(space::WINDOW_MARGIN);
    let gap = px(POPOVER_GAP);
    let below = (viewport.height - target.bottom() - gap - margin).max(px(0.0));
    let above = (target.top() - gap - margin).max(px(0.0));
    if shown < below - px(FIT_TOLERANCE) || below >= above {
        PopoverFit {
            below: true,
            max_height: below,
        }
    } else {
        PopoverFit {
            below: false,
            max_height: above,
        }
    }
}

pub fn popover_layer(
    id: impl Into<ElementId>,
    near: Option<Bounds<Pixels>>,
    alpha: f32,
    content: impl IntoElement,
    window: &mut Window,
    cx: &mut App,
) -> Stateful<Div> {
    let id = id.into();
    let content = div()
        .opacity(alpha)
        .flex()
        .flex_col()
        .max_w_full()
        .min_h_0()
        .child(content);
    let layer = div().id(id.clone()).absolute().inset_0().occlude();
    let margin = px(space::WINDOW_MARGIN);
    let Some(target) = near else {
        return layer
            .flex()
            .flex_col()
            .items_center()
            .p(margin)
            .child(content.max_h_full());
    };
    let key = ElementId::NamedChild(Arc::new(id), "fit".into());
    let shown = window.use_keyed_state(key, cx, |_, _| Cell::new(px(0.0)));
    let fit = popover_fit(target, window.viewport_size(), shown.read(cx).get());
    let content =
        content
            .max_h(fit.max_height)
            .on_children_prepainted(move |bounds, window, cx| {
                let height = bounds.first().map_or(px(0.0), |b| b.size.height);
                if shown.read(cx).replace(height) != height {
                    window.request_animation_frame();
                }
            });
    let (anchor, corner, dy) = if fit.below {
        (
            Anchor::TopLeft,
            Anchor::BottomLeft,
            px(POPOVER_GAP) - margin,
        )
    } else {
        (
            Anchor::BottomLeft,
            Anchor::TopLeft,
            margin - px(POPOVER_GAP),
        )
    };
    layer.child(
        anchored()
            .anchor(anchor)
            .attach(target, corner)
            .offset(point(-margin, dy))
            .snap_to_window()
            .child(div().p(margin).child(content)),
    )
}

pub fn backdrop(id: impl Into<ElementId>, alpha: f32, dialog: impl IntoElement) -> Stateful<Div> {
    let shade: Hsla = Hsla::from(palette().canvas).opacity(theme::fills().dialog_backdrop * alpha);
    div()
        .id(id)
        .absolute()
        .inset_0()
        .occlude()
        .flex()
        .items_center()
        .justify_center()
        .p(px(space::WINDOW_MARGIN))
        .bg(shade)
        .child(
            div()
                .opacity(alpha)
                .flex()
                .flex_col()
                .max_w_full()
                .max_h_full()
                .min_h_0()
                .child(dialog),
        )
}
