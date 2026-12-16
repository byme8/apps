use std::time::Duration;

use gpui::{
    AnyElement, App, Div, ElementId, Rgba, Role, SharedString, Stateful, Window, div, prelude::*,
    px,
};

use crate::columns::ROW_HEIGHT;
use crate::icons;
pub use crate::selection::{Highlight, RowMark};
use crate::theme::{layout, palette, stroke, text};
use crate::widgets::{UNIT_GAP, ValueUnit, tip};

pub use crate::table_disclosure::Disclosure;
pub(crate) use crate::table_disclosure::{disclosure_slot, expanded};
pub use crate::table_header::{HeaderCell, header_cell, header_row, header_row_with_totals};
pub use crate::table_parts::{
    CellAlign, CellWidth, RowShell, TAG_FILL, TAG_GAP, TAG_MAX_WIDTH, TAG_PAD_X, row_shell,
    table_frame, table_frame_persistent_x, tag_pill, text_cell,
};
pub use crate::table_resize::{
    ColumnResize, RESIZE_ZONE, ResizeStart, dragged_width, fit_width, min_width, resize_grip,
};
pub use crate::table_section::{
    SECTION_COUNT_GAP, SECTION_ROW_HEIGHT, SectionRow, note_row, section_row, section_row_glided,
    section_row_marked,
};
pub use crate::table_type_ahead::TypeAhead;

pub const TYPE_AHEAD_RESET: Duration = Duration::from_millis(1000);
pub const INDENT: f32 = 12.0;
pub const CELL_PAD_X: f32 = 8.0;
pub const NAME_MIN_WIDTH: f32 = 240.0;
pub const LABEL_LINE: f32 = text::LINE_SMALL;
pub const TOTAL_LINE: f32 = 14.0;
pub const TOTALS_PAD_Y: f32 = 2.0;
pub const TOTALS_HEADER_HEIGHT: f32 =
    LABEL_LINE + TOTAL_LINE + 2.0 * TOTALS_PAD_Y + stroke::HAIRLINE;
pub const ARROW_GAP: f32 = 4.0;
pub const CHEVRON_HIT_WIDTH: f32 = 24.0;

#[derive(Clone)]
pub struct Cell {
    pub number: SharedString,
    pub unit: SharedString,
    pub color: Rgba,
    pub width: f32,
    pub unit_slot: Option<f32>,
    pub tooltip: Option<SharedString>,
}

pub struct TreeRow {
    pub name: SharedString,
    pub depth: usize,
    pub disclosure: Disclosure,
    pub cells: Vec<Cell>,
    pub selected: bool,
    pub tooltip: SharedString,
    pub name_min_width: f32,
}

pub fn tree_row(
    id: impl Into<ElementId>,
    r: TreeRow,
    on_toggle: impl Fn(&mut Window, &mut App) + 'static,
) -> Stateful<Div> {
    tree_row_tinted(id, r, palette().text, on_toggle)
}

pub fn tree_row_tinted(
    id: impl Into<ElementId>,
    r: TreeRow,
    name_color: Rgba,
    on_toggle: impl Fn(&mut Window, &mut App) + 'static,
) -> Stateful<Div> {
    let mark = if r.selected {
        RowMark::Focused
    } else {
        RowMark::Plain
    };
    tree_row_marked(id, r, mark, name_color, on_toggle)
}

pub fn tree_row_marked(
    id: impl Into<ElementId>,
    r: TreeRow,
    mark: RowMark,
    name_color: Rgba,
    on_toggle: impl Fn(&mut Window, &mut App) + 'static,
) -> Stateful<Div> {
    tree_row_glided(id, r, mark, name_color, Highlight::default(), on_toggle)
}

pub fn tree_row_glided(
    id: impl Into<ElementId>,
    r: TreeRow,
    mark: RowMark,
    name_color: Rgba,
    highlight: Highlight,
    on_toggle: impl Fn(&mut Window, &mut App) + 'static,
) -> Stateful<Div> {
    tree_row_tagged(
        id,
        r,
        RowExtras::default(),
        mark,
        name_color,
        highlight,
        on_toggle,
    )
}

#[derive(Default)]
pub struct RowExtras {
    pub tag: Option<SharedString>,
    pub trail: Option<AnyElement>,
}

pub fn tree_row_tagged(
    id: impl Into<ElementId>,
    r: TreeRow,
    extras: RowExtras,
    mark: RowMark,
    name_color: Rgba,
    highlight: Highlight,
    on_toggle: impl Fn(&mut Window, &mut App) + 'static,
) -> Stateful<Div> {
    let look = RowLook {
        mark,
        name_color,
        highlight,
    };
    row_body(id, r, None, extras, look, on_toggle)
}

pub struct RowLook {
    pub mark: RowMark,
    pub name_color: Rgba,
    pub highlight: Highlight,
}

pub fn tree_row_led(
    id: impl Into<ElementId>,
    r: TreeRow,
    lead: AnyElement,
    extras: RowExtras,
    look: RowLook,
    on_toggle: impl Fn(&mut Window, &mut App) + 'static,
) -> Stateful<Div> {
    row_body(id, r, Some(lead), extras, look, on_toggle)
}

fn row_body(
    id: impl Into<ElementId>,
    r: TreeRow,
    lead: Option<AnyElement>,
    extras: RowExtras,
    look: RowLook,
    on_toggle: impl Fn(&mut Window, &mut App) + 'static,
) -> Stateful<Div> {
    let RowLook {
        mark,
        name_color,
        highlight,
    } = look;
    let RowExtras { tag, trail } = extras;
    let p = palette();
    let filled = matches!(mark, RowMark::Focused | RowMark::Selected);
    let strong = filled.then_some(p.text_strong);
    let chevron = disclosure_slot(r.disclosure, strong.unwrap_or(p.line_strong), on_toggle);
    let label = div()
        .min_w_0()
        .truncate()
        .text_color(strong.unwrap_or(name_color))
        .child(r.name.clone());
    let name = div()
        .flex_1()
        .min_w(px(r.name_min_width))
        .h_full()
        .flex()
        .items_center()
        .pl(px(CELL_PAD_X + r.depth as f32 * INDENT))
        .pr(px(CELL_PAD_X))
        .child(chevron)
        .children(lead.map(|l| div().flex_none().mr(px(icons::LEAD_GAP)).child(l)))
        .when(tag.is_some(), |d| d.overflow_hidden())
        .child(if tag.is_some() {
            label.flex_shrink_0()
        } else {
            label.flex_1()
        })
        .children(tag.map(tag_pill));
    let cells = r.cells.into_iter().enumerate().map(move |(i, c)| {
        div()
            .id(("cell", i))
            .when_some(c.tooltip, |d, text| d.tooltip(tip(text)))
            .flex_none()
            .w(px(c.width))
            .h_full()
            .flex()
            .items_center()
            .justify_end()
            .px(px(CELL_PAD_X))
            .overflow_hidden()
            .child(ValueUnit {
                number: c.number,
                unit: c.unit,
                number_color: strong.unwrap_or(c.color),
                unit_color: strong.unwrap_or(p.text_dim),
                unit_slot: c.unit_slot.unwrap_or(layout::UNIT_SLOT),
                unit_gap: UNIT_GAP,
            })
    });
    let snapshot = crate::snapshot::tag(format!("row \"{}\"", r.name));
    let content = snapshot
        .into_iter()
        .map(IntoElement::into_any_element)
        .chain([name.into_any_element()])
        .chain(trail)
        .chain(cells.map(IntoElement::into_any_element));
    let shell = RowShell {
        height: ROW_HEIGHT,
        group: "table-row",
        mark,
        highlight,
    };
    row_shell(id, shell, content.collect::<Vec<_>>())
        .role(Role::TreeItem)
        .aria_label(r.name)
        .aria_selected(filled)
        .when_some(expanded(r.disclosure), |d, e| d.aria_expanded(e))
        .tooltip(tip(r.tooltip))
}
