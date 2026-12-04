use std::sync::Arc;

use gpui::{AnyElement, Div, ElementId, IntoElement, ScrollHandle, Stateful, div, prelude::*, px};

use crate::columns::HEADER_HEIGHT;
use crate::scrollbar::{ScrollSource, scroll_area_xy};
use crate::selection::{Highlight, RowMark, row_fill};
use crate::table::CELL_PAD_X;
use crate::theme::{palette, radius, space};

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

pub fn text_cell(width: CellWidth, align: CellAlign, content: impl IntoElement) -> Div {
    let cell = div().h_full().flex().items_center().px(px(CELL_PAD_X)).overflow_hidden();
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
    let filled = matches!(shell.mark, RowMark::Focused | RowMark::Selected);
    let outlined = matches!(shell.mark, RowMark::Focused | RowMark::Cursor);
    let base = div().flex().items_center().size_full().rounded(px(radius::ROW));
    let inner = row_fill(base, filled, shell.highlight, shell.group)
        .children(content)
        .when(outlined, |d| {
            d.child(
                div()
                    .absolute()
                    .inset_0()
                    .rounded(px(radius::ROW))
                    .border_1()
                    .border_color(palette().line_strong),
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
    header: impl IntoElement,
    body: impl IntoIterator<Item = AnyElement>,
) -> Div {
    let id: ElementId = id.into();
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
    let bars = ElementId::NamedChild(Arc::new(id), "bars".into());
    scroll_area_xy(bars, rows_source, HEADER_HEIGHT, scroll_x.clone(), scroller)
}
