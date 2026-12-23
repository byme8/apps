use gpui::{Div, ElementId, SharedString, Stateful, div, prelude::*, px};

use crate::elevation;
use crate::focus::{self, Kind};
use crate::theme::{self, palette, radius, space, text};
use crate::{glyph, snapshot};

pub const SELECT_GAP: f32 = 6.0;
const QUIET_CARET: f32 = 12.0;
const SUMMARY_ALPHA: f32 = 0.8;

pub fn select_button(
    id: impl Into<ElementId>,
    value: impl Into<SharedString>,
    detail: Option<SharedString>,
    enabled: bool,
) -> Stateful<Div> {
    let p = palette();
    let base = face(id, value.into(), detail, enabled, text::CONTROL)
        .px(px(space::CONTROL_PAD_X))
        .border_1()
        .border_color(if enabled { p.control_line } else { p.line });
    let base = focus::control(base, Kind::Button, enabled, radius::BUTTON, 1.0);
    if !enabled {
        return base.text_color(p.text_dim).opacity(theme::DISABLED_ALPHA);
    }
    states(base.bg(p.control).text_color(p.text)).shadow(elevation::control())
}

pub fn quiet_select(
    id: impl Into<ElementId>,
    value: impl Into<SharedString>,
    detail: Option<SharedString>,
    enabled: bool,
) -> Stateful<Div> {
    quiet(
        face(id, value.into(), detail, enabled, QUIET_CARET),
        enabled,
    )
}

pub fn quiet_summary(
    id: impl Into<ElementId>,
    value: impl Into<SharedString>,
    detail: Option<SharedString>,
    enabled: bool,
) -> Stateful<Div> {
    let mut bright = palette().text;
    bright.a = SUMMARY_ALPHA;
    quiet(face(id, value.into(), detail, enabled, 0.0), enabled).text_color(bright)
}

pub fn quiet_glyph_select(
    id: impl Into<ElementId>,
    glyph: char,
    value: impl Into<SharedString>,
    enabled: bool,
) -> Stateful<Div> {
    let mark = div()
        .flex_none()
        .font_family(theme::icon_family())
        .text_size(px(text::CONTROL))
        .line_height(px(text::CONTROL))
        .child(SharedString::from(glyph.to_string()));
    let face = face_with(id, Some(mark), value.into(), None, enabled, QUIET_CARET);
    quiet(face, enabled)
}

fn quiet(face: Stateful<Div>, enabled: bool) -> Stateful<Div> {
    let base = face
        .font_weight(theme::MEDIUM)
        .text_color(palette().text_dim);
    let base = focus::control(base, Kind::Button, enabled, radius::BUTTON, 0.0);
    if !enabled {
        return base.opacity(theme::DISABLED_ALPHA);
    }
    let p = palette();
    base.cursor_pointer()
        .hover(move |s| s.bg(theme::quiet_hover()).text_color(p.text))
        .active(move |s| s.bg(p.control_active).text_color(p.text))
}

fn states(base: Stateful<Div>) -> Stateful<Div> {
    let p = palette();
    base.cursor_pointer()
        .hover(|s| s.bg(theme::outlined_hover()))
        .active(move |s| s.bg(p.control_active).text_color(p.text_strong))
}

fn face(
    id: impl Into<ElementId>,
    value: SharedString,
    detail: Option<SharedString>,
    enabled: bool,
    caret_size: f32,
) -> Stateful<Div> {
    face_with(id, None, value, detail, enabled, caret_size)
}

fn face_with(
    id: impl Into<ElementId>,
    lead: Option<Div>,
    value: SharedString,
    detail: Option<SharedString>,
    enabled: bool,
    caret_size: f32,
) -> Stateful<Div> {
    let p = palette();
    let caret = div()
        .flex_none()
        .font_family(theme::icon_family())
        .text_size(px(caret_size))
        .line_height(px(caret_size))
        .text_color(p.text_dim)
        .child(SharedString::from(glyph::CARET_DOWN.to_string()));
    div()
        .id(id)
        .flex()
        .items_center()
        .gap(px(SELECT_GAP))
        .h(px(space::CONTROL_HEIGHT))
        .px(px(space::ITEM_X))
        .rounded(px(radius::BUTTON))
        .text_size(px(text::CONTROL))
        .whitespace_nowrap()
        .children(snapshot::control("select", &value, enabled))
        .children(lead)
        .child(div().flex_shrink(1.0).min_w_0().truncate().child(value))
        .child(
            div()
                .flex_1()
                .min_w_0()
                .truncate()
                .text_color(p.text_dim)
                .children(detail),
        )
        .when(caret_size > 0.0, |face| face.child(caret))
}
