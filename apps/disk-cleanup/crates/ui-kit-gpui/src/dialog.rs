use gpui::{
    Div, ElementId, Hsla, PathBuilder, Role, ScrollHandle, SharedString, Stateful, Toggled, Window,
    canvas, div, point, prelude::*, px,
};

use std::sync::Arc;

use crate::focus::{self, Kind};
pub use crate::focus::{SelectRadio, on_select, radio_group};
pub use crate::path_fit::path_text;
use crate::motion::ease;
use crate::scrollbar::scrollbar;
use crate::theme::{self, palette, radius, space, text};

pub const FADE: f64 = 1.0 / 12.0;
pub const BACKDROP: f32 = 100.0 / 255.0;
pub const LIST_MAX_HEIGHT: f32 = 240.0;
pub const LIST_ROW_HEIGHT: f32 = 22.0;
const CHECK_BOX: f32 = 14.0;
const RADIO_DOT: f32 = 6.0;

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
        .p(px(space::DIALOG_PAD))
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
                .text_size(px(text::HEADING))
                .font_weight(theme::STRONG)
                .text_color(palette().text_strong)
                .child(title),
        )
}

pub fn subtitle(line: impl Into<SharedString>) -> Div {
    div().mt(px(4.0)).text_color(palette().text_dim).child(line.into())
}

pub fn item_list(id: impl Into<ElementId>, items: impl IntoIterator<Item = (String, String)>) -> Div {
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
    let bar = scroll.map(|s| scrollbar(ElementId::NamedChild(Arc::new(id.clone()), "bar".into()), s.clone()));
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
        .my(px(12.0))
        .px(px(12.0))
        .py(px(8.0))
        .rounded(px(radius::INSET))
        .bg(p.canvas)
        .child(div().relative().child(rows).children(bar))
}

pub fn warning(lead: impl Into<SharedString>, paths: impl IntoIterator<Item = String>) -> Div {
    let p = palette();
    let mut block = div()
        .flex()
        .flex_col()
        .gap(px(3.0))
        .mb(px(4.0))
        .child(div().text_color(p.danger).child(lead.into()));
    for (i, path) in paths.into_iter().enumerate() {
        block = block.child(
            path_text(ElementId::NamedInteger("warning-path".into(), i as u64), path).text_color(p.danger_text),
        );
    }
    block
}

pub fn checkbox(id: impl Into<SharedString>, label: impl Into<SharedString>, checked: bool) -> Stateful<Div> {
    let tick = canvas(
        |_, _, _| (),
        move |bounds, (), window, _| {
            if !checked {
                return;
            }
            let c = bounds.center();
            let mut path = PathBuilder::stroke(px(1.6));
            path.move_to(point(c.x - px(3.5), c.y));
            path.line_to(point(c.x - px(1.0), c.y + px(2.5)));
            path.line_to(point(c.x + px(3.5), c.y - px(2.5)));
            if let Ok(path) = path.build() {
                window.paint_path(path, palette().text_strong);
            }
        },
    )
    .size_full();
    toggle_row(id.into(), label.into(), Role::CheckBox, checked, 3.0, tick)
}

pub fn radio(id: impl Into<SharedString>, label: impl Into<SharedString>, selected: bool) -> Stateful<Div> {
    let dot = div()
        .size_full()
        .flex()
        .items_center()
        .justify_center()
        .when(selected, |d| {
            d.child(div().size(px(RADIO_DOT)).rounded_full().bg(palette().text_strong))
        });
    toggle_row(id.into(), label.into(), Role::RadioButton, selected, CHECK_BOX / 2.0, dot)
}

fn toggle_row(
    group: SharedString,
    label: SharedString,
    role: Role,
    on: bool,
    mark_radius: f32,
    mark: impl IntoElement,
) -> Stateful<Div> {
    let p = palette();
    let kind = if role == Role::RadioButton { Kind::Radio } else { Kind::Checkbox };
    let row = div()
        .id(ElementId::Name(group.clone()))
        .role(role)
        .aria_label(label.clone())
        .aria_toggled(if on { Toggled::True } else { Toggled::False })
        .flex()
        .items_center()
        .gap(px(6.0))
        .py(px(2.0))
        .px(px(4.0))
        .ml(px(-5.0))
        .rounded(px(radius::BUTTON))
        .border_1()
        .border_color(theme::tint(p.line_strong, 0.0))
        .cursor_pointer()
        .group(group.clone());
    focus::control(row, kind, true, radius::BUTTON, 1.0)
        .child(
            div()
                .flex_none()
                .size(px(CHECK_BOX))
                .rounded(px(mark_radius))
                .bg(p.raised)
                .group_hover(group.clone(), move |s| s.bg(p.raised_hover))
                .child(mark),
        )
        .child(
            div()
                .text_color(p.text)
                .group_hover(group, move |s| s.text_color(p.text_strong))
                .child(label),
        )
}

pub fn actions() -> Div {
    div().mt(px(14.0)).flex().justify_end().gap(px(space::ITEM_X))
}

pub fn backdrop(id: impl Into<ElementId>, alpha: f32, dialog: impl IntoElement) -> Stateful<Div> {
    let shade: Hsla = gpui::black().opacity(BACKDROP * alpha);
    div()
        .id(id)
        .absolute()
        .inset_0()
        .occlude()
        .flex()
        .items_center()
        .justify_center()
        .bg(shade)
        .child(div().opacity(alpha).child(dialog))
}
