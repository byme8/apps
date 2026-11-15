use gpui::{App, Div, ElementId, Rgba, Role, SharedString, Stateful, div, img, prelude::*, px};
use ui_kit_gpui::icons::glyph;
use ui_kit_gpui::spinner::spinner;
use ui_kit_gpui::theme::{palette, radius, space, text};

use crate::icons::{self, Icon};

pub const ROW_HEIGHT: f32 = 36.0;
const PAD_X: f32 = 12.0;
const ICON_GAP: f32 = 10.0;
const TAG_GAP: f32 = 16.0;
const GLYPH_SIZE: f32 = 16.0;
const MARK_SIZE: f32 = 15.0;

const STATUS_MAX_W: f32 = 240.0;
const SPINNER_SIZE: f32 = 14.0;

pub enum RowStatus {
    Running(f64),
    Text(SharedString, f32),
    Error(SharedString, f32),
}

pub struct ResultRow {
    pub icon: Icon,
    pub name: SharedString,
    pub tag: SharedString,
    pub highlighted: bool,
    pub nobs: Option<bool>,
    pub status: Option<RowStatus>,
}

fn status_slot(status: RowStatus, text_color: Rgba) -> Div {
    let p = palette();
    let slot = div()
        .flex_none()
        .max_w(px(STATUS_MAX_W))
        .min_w_0()
        .flex()
        .items_center()
        .justify_end();
    let line = |t: SharedString, color: Rgba, alpha: f32| {
        div()
            .min_w_0()
            .truncate()
            .text_size(px(text::SMALL))
            .text_color(color)
            .opacity(alpha)
            .child(t)
    };
    match status {
        RowStatus::Running(now) => slot.child(spinner(now, SPINNER_SIZE, p.text_dim)),
        RowStatus::Text(t, alpha) => slot.child(line(t, text_color, alpha)),
        RowStatus::Error(e, alpha) => slot.child(line(e, p.danger_text, alpha)),
    }
}

fn nobs_mark(unbuilt: bool, tag_color: Rgba) -> Div {
    let mut mark = div()
        .flex_none()
        .ml(px(TAG_GAP - ICON_GAP))
        .flex()
        .items_center()
        .gap(px(6.0));
    if unbuilt {
        mark = mark.child(
            div()
                .text_size(px(text::SMALL))
                .text_color(tag_color)
                .child("build"),
        );
    }
    match crate::brand::image(crate::brand::MARK) {
        Some(image) => mark.child(img(image).size(px(MARK_SIZE))),
        None => mark,
    }
}

fn icon_slot(icon: &Icon, color: Rgba, cx: &App) -> Div {
    let slot = div()
        .flex_none()
        .size(px(icons::SIZE_PX))
        .flex()
        .items_center()
        .justify_center();
    match icon {
        Icon::Glyph(code) => slot.child(glyph(*code, GLYPH_SIZE, color, cx)),
        Icon::Brand(file) => match crate::brand::image(file) {
            Some(image) => slot.child(img(image).size(px(icons::SIZE_PX))),
            None => slot.child(glyph(icons::APP_WINDOW, GLYPH_SIZE, color, cx)),
        },
        Icon::Shell { name, fallback } if icons::failed(name, cx) => {
            slot.child(glyph(*fallback, GLYPH_SIZE, color, cx))
        }
        Icon::Shell { name, .. } => {
            slot.child(img(icons::image(name.clone())).size(px(icons::SIZE_PX)))
        }
    }
}

pub fn result_row(id: impl Into<ElementId>, r: ResultRow, cx: &App) -> Stateful<Div> {
    let p = palette();
    let mut inner = div()
        .flex()
        .items_center()
        .size_full()
        .px(px(PAD_X))
        .gap(px(ICON_GAP))
        .rounded(px(radius::ROW))
        .border_1();
    inner = if r.highlighted {
        inner.bg(p.select).border_color(p.line_strong)
    } else {
        inner
            .border_color(gpui::transparent_black())
            .group_hover("result-row", move |s| s.bg(p.panel))
    };
    let name_color = if r.highlighted { p.text_strong } else { p.text };
    let tag_color = if r.highlighted { p.text } else { p.text_dim };
    let text_dim_color = p.text_dim;
    let glyph_color = if r.highlighted { p.icon } else { p.icon_dim };
    div()
        .id(id)
        .role(Role::ListBoxOption)
        .aria_label(r.name.clone())
        .aria_selected(r.highlighted)
        .group("result-row")
        .flex_none()
        .w_full()
        .h(px(ROW_HEIGHT))
        .px(px(space::ROW_INSET_X))
        .py(px(space::ROW_INSET_Y))
        .cursor_pointer()
        .child(
            inner
                .child(icon_slot(&r.icon, glyph_color, cx))
                .child(
                    div()
                        .flex_1()
                        .min_w_0()
                        .truncate()
                        .text_color(name_color)
                        .child(r.name),
                )
                .children(r.status.map(|s| status_slot(s, name_color)))
                .child(match r.nobs {
                    Some(unbuilt) => nobs_mark(unbuilt, text_dim_color),
                    None => div()
                        .flex_none()
                        .ml(px(TAG_GAP - ICON_GAP))
                        .text_size(px(text::SMALL))
                        .text_color(tag_color)
                        .child(r.tag),
                }),
        )
}
