use std::ops::Range;

use gpui::{
    AnyElement, App, Bounds, Div, ElementId, Pixels, Point, Role, SharedString, Stateful,
    Toggled, UniformListDecoration, Window, div, prelude::*, px, relative,
};

use crate::glyph;
use crate::icons;
use crate::inspect::InspectExt;
use crate::theme::{self, palette, radius, space, text};
use crate::widgets::{ValueUnit, tip};

pub const COL_WIDTH: f32 = 304.0;
pub const HEADER_HEIGHT: f32 = 34.0;
pub const ROW_HEIGHT: f32 = 26.0;

// DEPRECATED: the dark-mode blend strengths from canvas toward line_strong (danger when marked),
// no longer accent alphas; read `theme::fills()` for the active mode.
pub const BAR_REST: f32 = theme::Fills::DARK.column_bar_rest;
// DEPRECATED: see `BAR_REST`.
pub const BAR_FOCUSED: f32 = theme::Fills::DARK.column_bar_focused;
// DEPRECATED: see `BAR_REST`.
pub const BAR_MARKED: f32 = theme::Fills::DARK.column_bar_marked;

const HEADER_PAD_X: f32 = 14.0;
const HEADER_SIZE_GAP: f32 = 10.0;
const HEADER_TITLE_GAP: f32 = 12.0;
const ICON_SLOT: f32 = 30.0;
const NAME_SIZE_GAP: f32 = 10.0;
const CHEVRON_SLOT: f32 = 20.0;
const CHEVRON_PAD: f32 = 3.0;
const EMPTY_INSET: f32 = 14.0;
const BAR_MIN_WIDTH: f32 = 2.0;
pub const BAR_EDGE: f32 = 2.0;
pub const BAR_EDGE_FOCUSED: f32 = 3.0;
const WARNING_GAP: f32 = 6.0;

pub fn header(
    id: impl Into<ElementId>,
    title: impl Into<SharedString>,
    sort_label: impl Into<SharedString>,
    size: &str,
    tooltip: impl Into<SharedString>,
) -> Stateful<Div> {
    let p = palette();
    div()
        .id(id)
        .role(Role::Button)
        .flex_none()
        .flex()
        .items_center()
        .h(px(HEADER_HEIGHT))
        .pl(px(HEADER_PAD_X))
        .pr(px(space::ROW_INSET_X + CHEVRON_SLOT))
        .bg(p.panel)
        .border_b_1()
        .border_color(p.line)
        .cursor_pointer()
        .hover(move |s| s.bg(p.raised))
        .active(move |s| s.bg(p.select))
        .tooltip(tip(tooltip))
        .child(
            div()
                .flex_1()
                .min_w_0()
                .truncate()
                .font_weight(theme::STRONG)
                .text_color(p.text_strong)
                .child(title.into()),
        )
        .child(div().flex_none().w(px(HEADER_TITLE_GAP)))
        .child(
            div()
                .flex_none()
                .whitespace_nowrap()
                .text_size(px(text::SMALL))
                .text_color(p.text_dim)
                .child(sort_label.into())
                .inspect_as("sort mode"),
        )
        .child(div().flex_none().w(px(HEADER_SIZE_GAP)))
        .child(ValueUnit::size(size, Some(p.text_dim)))
}

pub fn empty_note(message: impl Into<SharedString>) -> Div {
    div()
        .pt(px(EMPTY_INSET))
        .pl(px(EMPTY_INSET))
        .text_color(palette().text_dim)
        .child(message.into())
}

#[derive(Clone, Default)]
pub struct Row {
    pub name: SharedString,
    pub size: SharedString,
    pub share: f32,
    pub grow: f32,
    pub is_dir: bool,
    pub unreadable: bool,
    pub selected: bool,
    pub column_focused: bool,
    pub marked: bool,
    pub mark_progress: f32,
    pub highlight: Option<f32>,
}

pub fn row(id: impl Into<ElementId>, r: Row) -> Stateful<Div> {
    let p = palette();
    let (inset_x, inset_y) = (space::ROW_INSET_X, space::ROW_INSET_Y);
    let cursor = r.selected && r.column_focused;
    let frac = r.share;
    let tip_text: SharedString =
        format!("{}\n{} ({:.1}% of folder)", r.name, r.size, frac * 100.0).into();

    let mut el = div()
        .id(id)
        .role(Role::ListBoxOption)
        .aria_label(r.name.clone())
        .aria_selected(r.selected)
        .aria_toggled(if r.marked { Toggled::True } else { Toggled::False })
        .group("row")
        .relative()
        .flex_none()
        .w_full()
        .h(px(ROW_HEIGHT))
        .px(px(inset_x))
        .py(px(inset_y))
        .overflow_hidden()
        .tooltip(tip(tip_text));

    if let Some(offset) = r.highlight
        && offset.abs() < ROW_HEIGHT
    {
        let fill = if r.column_focused { p.select } else { p.raised };
        el = el.child(
            div()
                .absolute()
                .left(px(inset_x))
                .right(px(inset_x))
                .top(px(offset + inset_y))
                .h(px(ROW_HEIGHT - 2.0 * inset_y))
                .rounded(px(radius::ROW))
                .bg(fill),
        );
    }

    let mut inner = div().relative().size_full().rounded(px(radius::ROW));
    if !r.selected {
        inner = inner.group_hover("row", move |s| s.bg(p.raised));
    }
    if frac > 0.0 {
        let mark = r.mark_progress;
        let f = theme::fills();
        let rest = if cursor { f.column_bar_focused } else { f.column_bar_rest };
        let bar = theme::lerp(
            theme::lerp(p.canvas, p.line_strong, rest),
            theme::lerp(p.canvas, p.danger, f.column_bar_marked),
            mark,
        );
        let edge = if cursor { BAR_EDGE_FOCUSED } else { BAR_EDGE };
        inner = inner.child(
            div()
                .absolute()
                .left_0()
                .top_0()
                .h_full()
                .w(relative((frac * r.grow).clamp(0.0, 1.0)))
                .min_w(px(BAR_MIN_WIDTH))
                .rounded(px(radius::ROW))
                .bg(bar)
                .border_b(px(edge))
                .border_color(theme::lerp(p.accent, p.danger, mark)),
        );
    }

    let text_color = if cursor {
        p.text_strong
    } else if r.marked {
        p.danger_text
    } else {
        p.text
    };
    let icon = if r.marked {
        icons::check_badge(p.danger).into_any_element()
    } else if r.is_dir {
        icons::folder().into_any_element()
    } else {
        icons::file().into_any_element()
    };
    let warning = r.unreadable.then(|| {
        div()
            .flex_none()
            .pl(px(WARNING_GAP))
            .font_family(theme::icon_family())
            .text_size(px(text::BODY))
            .line_height(px(text::BODY))
            .text_color(p.danger_text)
            .child(SharedString::from(glyph::WARNING.to_string()))
            .inspect_as("row warning")
    });
    let mut chevron = div()
        .flex_none()
        .flex()
        .items_center()
        .w(px(CHEVRON_SLOT))
        .pl(px(CHEVRON_PAD));
    if r.is_dir {
        let color = if cursor { p.text_strong } else { p.line_strong };
        chevron = chevron.child(icons::chevron(color));
    }
    inner = inner.child(
        div()
            .relative()
            .flex()
            .items_center()
            .size_full()
            .child(
                div()
                    .flex_none()
                    .flex()
                    .justify_center()
                    .items_center()
                    .w(px(ICON_SLOT))
                    .child(icon),
            )
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .truncate()
                    .text_color(text_color)
                    .child(r.name)
                    .inspect_as("row name"),
            )
            .children(warning)
            .child(div().flex_none().w(px(NAME_SIZE_GAP)))
            .child(
                ValueUnit::size(&r.size, cursor.then_some(p.text_strong)).inspect_as("row size"),
            )
            .child(chevron),
    );
    el.child(inner)
}

pub fn focus_outline(y: f32) -> Div {
    div()
        .absolute()
        .left(px(space::ROW_INSET_X))
        .right(px(space::ROW_INSET_X))
        .top(px(y + space::ROW_INSET_Y))
        .h(px(ROW_HEIGHT - 2.0 * space::ROW_INSET_Y))
        .rounded(px(radius::ROW))
        .border_1()
        .border_color(palette().line_strong)
}

pub struct FocusOutline {
    pub y: f32,
}

impl UniformListDecoration for FocusOutline {
    fn compute(
        &self,
        _: Range<usize>,
        _: Bounds<Pixels>,
        _: Point<Pixels>,
        _: Pixels,
        _: usize,
        _: &mut Window,
        _: &mut App,
    ) -> AnyElement {
        div()
            .relative()
            .size_full()
            .child(focus_outline(self.y))
            .into_any_element()
    }
}
