use gpui::{
    AnyElement, App, Div, FocusHandle, ScrollHandle, SharedString, Stateful, Window, div,
    prelude::*, px,
};

use crate::chrome::{
    TitleBarState, app_mark, breadcrumb, leading_inset, top_row, window_controls, window_edges,
};
use crate::elevation;
use crate::focus::focus_home;
use crate::inspect::InspectExt;
use crate::scrollbar::scrollbar;
use crate::snapshot;
use crate::theme::{self, MEDIUM, STRONG, fonts, palette, radius, space, text};

pub const PAGE_MAX: f32 = 760.0;
pub const PAGE_PAD: f32 = 24.0;
pub const SECTION_GAP: f32 = 32.0;
const SECTION_LINE: f32 = 24.0;
const CARD_FILL: f32 = 0.4;
const CARD_EDGE: f32 = 0.6;
const ROW_EDGE: f32 = 0.5;
pub const ROW_HEIGHT: f32 = 48.0;
pub const CELL_PAD: f32 = space::CARD_PAD;
pub const TITLE_GAP: f32 = 10.0;
pub const PAGE_NAME: &str = "Settings";

pub fn page() -> Div {
    div()
        .flex()
        .flex_col()
        .gap(px(SECTION_GAP))
        .w_full()
        .max_w(px(PAGE_MAX))
        .mx_auto()
        .p(px(PAGE_PAD))
}

pub fn section(title: &str, aside: Option<Div>) -> Div {
    let head = div()
        .flex()
        .items_center()
        .justify_between()
        .gap(px(CELL_PAD))
        .min_h(px(space::CONTROL_HEIGHT))
        .px(px(CELL_PAD))
        .mb(px(TITLE_GAP))
        .child(
            div()
                .text_size(px(text::SECTION))
                .line_height(px(SECTION_LINE))
                .font_weight(STRONG)
                .text_color(palette().text)
                .child(SharedString::from(title.to_owned())),
        )
        .children(aside);
    div().flex().flex_col().child(head)
}

pub fn card() -> Div {
    let p = palette();
    div()
        .flex()
        .flex_col()
        .rounded(px(radius::CARD))
        .border_1()
        .border_color(theme::tint(p.line, CARD_EDGE))
        .bg(theme::lerp(p.canvas, p.popover, CARD_FILL))
        .shadow(elevation::card())
        .overflow_hidden()
}

pub fn row(first: bool) -> Div {
    let r = div()
        .flex()
        .items_center()
        .gap(px(CELL_PAD))
        .min_h(px(ROW_HEIGHT))
        .px(px(CELL_PAD));
    if first {
        r
    } else {
        r.border_t_1()
            .border_color(theme::tint(palette().line, ROW_EDGE))
    }
}

pub fn row_title(label: impl Into<SharedString>) -> Div {
    div()
        .min_w_0()
        .truncate()
        .text_size(px(text::CONTROL))
        .line_height(px(text::LINE_CONTROL))
        .font_weight(MEDIUM)
        .text_color(palette().text)
        .child(label.into())
}

pub fn dim(label: impl Into<SharedString>) -> Div {
    div().text_color(palette().text_dim).child(label.into())
}

pub fn small_dim(label: impl Into<SharedString>) -> Div {
    dim(label)
        .text_size(px(text::SMALL))
        .line_height(px(text::LINE_BODY))
}

pub fn setting_row(
    first: bool,
    title: impl Into<SharedString>,
    detail: Option<SharedString>,
    about: impl IntoElement,
    control: impl IntoElement,
) -> Div {
    let head = div()
        .w_full()
        .flex()
        .items_center()
        .gap(px(space::ITEM_X))
        .child(row_title(title).flex_none())
        .children(detail.map(|detail| dim(detail).flex_1().min_w_0().truncate()));
    let told = div()
        .flex_1()
        .min_w_0()
        .flex()
        .flex_col()
        .gap(px(space::ITEM_Y))
        .child(head)
        .child(about);
    row(first)
        .py(px(space::INSET_PAD))
        .child(told)
        .child(div().flex_none().child(control))
}

pub struct Frame<'a> {
    pub title: &'a TitleBarState,
    pub glyph: char,
    pub app_name: &'static str,
    pub focus: &'a FocusHandle,
    pub scroll: &'a ScrollHandle,
}

pub fn frame(
    window: &Window,
    f: Frame,
    page: impl IntoElement,
    overlays: Vec<AnyElement>,
    cx: &App,
) -> Stateful<Div> {
    let body = scrolled_page(f.scroll, page);
    shell(window, &f, &[PAGE_NAME], body, overlays, cx)
}

pub(crate) fn scrolled_page(scroll: &ScrollHandle, page: impl IntoElement) -> Div {
    div()
        .relative()
        .flex_1()
        .min_w_0()
        .h_full()
        .child(
            div()
                .id("settings-page")
                .size_full()
                .overflow_y_scroll()
                .track_scroll(scroll)
                .child(page),
        )
        .child(scrollbar("settings-bar", scroll.clone()))
}

pub(crate) fn shell(
    window: &Window,
    f: &Frame,
    trail: &[&str],
    body: impl IntoElement,
    overlays: Vec<AnyElement>,
    cx: &App,
) -> Stateful<Div> {
    let p = palette();
    let top = top_row("settings-top", f.title)
        .pl(px(leading_inset()))
        .gap(px(space::ITEM_X * 2.0))
        .child(app_mark(f.glyph, f.app_name, cx))
        .child(div().flex_1().min_w_0().child(breadcrumb(trail)))
        .child(window_controls(window, p.canvas));
    focus_home(div().id("settings"), f.focus)
        .track_focus(f.focus)
        .relative()
        .size_full()
        .flex()
        .flex_col()
        .bg(p.canvas)
        .font_family(fonts(cx).body.clone())
        .text_size(px(text::BODY))
        .text_color(p.text)
        .child(top.inspect_as("title"))
        .child(
            div()
                .relative()
                .flex()
                .flex_1()
                .min_h_0()
                .child(body)
                .inspect_as("page"),
        )
        .child(window_edges(window))
        .children(overlays)
        .child(snapshot::probe())
}
