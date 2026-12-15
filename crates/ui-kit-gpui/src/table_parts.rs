use std::sync::Arc;

use gpui::{
    AnyElement, Div, ElementId, IntoElement, ScrollHandle, SharedString, Stateful, div, prelude::*,
    px,
};

use crate::scrollbar::{ScrollSource, scroll_area_xy, scroll_area_xy_persistent_x};
use crate::selection::{Highlight, RowMark, row_fill_mark};
use crate::table::CELL_PAD_X;
use crate::theme::{self, lerp, palette, radius, space};

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum CellWidth {
    Fixed(f32),
    Flex { min: f32 },
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum CellAlign {
    Start,
    End,
}

pub const TAG_GAP: f32 = 6.0;
pub const TAG_PAD_X: f32 = 6.0;
pub const TAG_FILL: f32 = 0.18;
pub const TAG_MAX_WIDTH: f32 = 160.0;

pub fn tag_pill(text: impl Into<SharedString>) -> Div {
    let p = palette();
    div()
        .min_w_0()
        .max_w(px(TAG_MAX_WIDTH))
        .ml(px(TAG_GAP))
        .px(px(TAG_PAD_X))
        .rounded(px(radius::MARK))
        .bg(lerp(p.panel, p.text_dim, TAG_FILL))
        .text_size(px(theme::text::SMALL))
        .text_color(p.text_dim)
        .truncate()
        .child(text.into())
}

pub fn text_cell(width: CellWidth, align: CellAlign, content: impl IntoElement) -> Div {
    let cell = div()
        .h_full()
        .flex()
        .items_center()
        .px(px(CELL_PAD_X))
        .overflow_hidden();
    let cell = match width {
        CellWidth::Fixed(w) => cell.flex_none().w(px(w)),
        CellWidth::Flex { min } => cell.flex_1().min_w(px(min)),
    };
    let cell = match align {
        CellAlign::Start => cell.justify_start(),
        CellAlign::End => cell.justify_end(),
    };
    cell.child(div().min_w_0().truncate().child(content))
}

pub struct RowShell {
    pub height: f32,
    pub group: &'static str,
    pub mark: RowMark,
    pub highlight: Highlight,
}

pub fn row_shell(
    id: impl Into<ElementId>,
    shell: RowShell,
    content: impl IntoIterator<Item = AnyElement>,
) -> Stateful<Div> {
    let cursor = shell.mark == RowMark::Cursor;
    let base = div()
        .flex()
        .items_center()
        .size_full()
        .rounded(px(radius::ROW));
    let inner = row_fill_mark(base, shell.mark, shell.highlight, shell.group)
        .children(content)
        .when(cursor, |d| {
            d.child(
                div()
                    .absolute()
                    .inset_0()
                    .rounded(px(radius::ROW))
                    .border_1()
                    .border_color(palette().line),
            )
        });
    div()
        .id(id)
        .group(shell.group)
        .flex_none()
        .w_full()
        .h(px(shell.height))
        .px(px(space::ROW_INSET_X))
        .py(px(space::ROW_INSET_Y))
        .child(inner)
}

pub fn table_frame<V: ScrollSource>(
    id: impl Into<ElementId>,
    scroll_x: &ScrollHandle,
    rows_source: V,
    min_width: f32,
    header_height: f32,
    header: impl IntoElement,
    body: impl IntoIterator<Item = AnyElement>,
) -> Div {
    let (id, scroller) = frame_scroller(id.into(), scroll_x, min_width, header, body);
    scroll_area_xy(id, rows_source, header_height, scroll_x.clone(), scroller)
}

pub fn table_frame_persistent_x<V: ScrollSource>(
    id: impl Into<ElementId>,
    scroll_x: &ScrollHandle,
    rows_source: V,
    min_width: f32,
    header_height: f32,
    header: impl IntoElement,
    body: impl IntoIterator<Item = AnyElement>,
) -> Div {
    let (id, scroller) = frame_scroller(id.into(), scroll_x, min_width, header, body);
    scroll_area_xy_persistent_x(id, rows_source, header_height, scroll_x.clone(), scroller)
}

fn frame_scroller(
    id: ElementId,
    scroll_x: &ScrollHandle,
    min_width: f32,
    header: impl IntoElement,
    body: impl IntoIterator<Item = AnyElement>,
) -> (ElementId, Stateful<Div>) {
    let content = div()
        .flex()
        .flex_col()
        .flex_1()
        .min_h_0()
        .w_full()
        .min_w(px(min_width))
        .child(header)
        .children(body);
    let scroller = div()
        .id(id.clone())
        .flex()
        .flex_col()
        .flex_1()
        .min_h_0()
        .overflow_x_scroll()
        .restrict_scroll_to_axis()
        .track_scroll(scroll_x)
        .child(content);
    (ElementId::NamedChild(Arc::new(id), "bars".into()), scroller)
}
