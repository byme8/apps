use gpui::{
    Div, ElementId, Hsla, PathBuilder, Role, SharedString, Stateful, Toggled, Window, canvas, div,
    point, prelude::*, px,
};

use crate::motion::ease;
use crate::theme::{self, palette, radius, space, text};

pub const FADE: f64 = 1.0 / 12.0;
pub const BACKDROP: f32 = 100.0 / 255.0;
pub const LIST_MAX_HEIGHT: f32 = 240.0;
pub const LIST_ROW_HEIGHT: f32 = 22.0;
const CHECK_BOX: f32 = 14.0;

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
    let p = palette();
    let mut rows = div()
        .id(id)
        .flex()
        .flex_col()
        .max_h(px(LIST_MAX_HEIGHT))
        .overflow_y_scroll();
    for (path, size) in items {
        rows = rows.child(
            div()
                .flex()
                .items_center()
                .justify_between()
                .gap(px(space::ITEM_X))
                .h(px(LIST_ROW_HEIGHT))
                .child(div().flex_1().min_w_0().truncate().child(path))
                .child(div().flex_none().text_color(p.text_dim).child(size)),
        );
    }
    div()
        .my(px(12.0))
        .px(px(12.0))
        .py(px(8.0))
        .rounded(px(radius::INSET))
        .bg(p.canvas)
        .child(rows)
}

pub fn warning(lead: impl Into<SharedString>, paths: impl IntoIterator<Item = String>) -> Div {
    let p = palette();
    let mut block = div()
        .flex()
        .flex_col()
        .gap(px(3.0))
        .mb(px(4.0))
        .child(div().text_color(p.danger).child(lead.into()));
    for path in paths {
        block = block.child(div().text_color(p.danger_text).truncate().child(path));
    }
    block
}

pub fn checkbox(id: impl Into<SharedString>, label: impl Into<SharedString>, checked: bool) -> Stateful<Div> {
    let p = palette();
    let group: SharedString = id.into();
    let id = ElementId::Name(group.clone());
    let label = label.into();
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
    div()
        .id(id)
        .role(Role::CheckBox)
        .aria_label(label.clone())
        .aria_toggled(if checked { Toggled::True } else { Toggled::False })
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
        .group(group.clone())
        .child(
            div()
                .flex_none()
                .size(px(CHECK_BOX))
                .rounded(px(3.0))
                .bg(p.raised)
                .group_hover(group.clone(), move |s| s.bg(p.raised_hover))
                .child(tick),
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
