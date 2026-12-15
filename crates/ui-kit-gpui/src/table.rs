use std::time::{Duration, Instant};

use gpui::{
    AnyElement, App, Div, ElementId, MouseButton, Rgba, Role, SharedString, Stateful, Window, div,
    prelude::*, px,
};

use crate::columns::{HEADER_HEIGHT, ROW_HEIGHT};
use crate::icons;
pub use crate::selection::{Highlight, RowMark};
use crate::theme::{self, layout, palette, space, stroke, text};
use crate::widgets::{UNIT_GAP, ValueUnit, tip};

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

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Disclosure {
    Leaf,
    Collapsed,
    Expanded,
}

pub struct HeaderCell {
    pub label: SharedString,
    pub arrow: Option<&'static str>,
    pub total: Option<SharedString>,
    pub width: Option<f32>,
    pub unit_slot: Option<f32>,
    pub accessible: SharedString,
}

pub fn header_row() -> Div {
    header_row_sized(HEADER_HEIGHT)
}

pub fn header_row_with_totals() -> Div {
    header_row_sized(TOTALS_HEADER_HEIGHT)
}

fn header_row_sized(height: f32) -> Div {
    let p = palette();
    div()
        .flex()
        .flex_none()
        .w_full()
        .h(px(height))
        .px(px(space::ROW_INSET_X))
        .border_b_1()
        .border_color(p.line)
}

pub fn header_cell(id: impl Into<ElementId>, c: HeaderCell) -> Stateful<Div> {
    let p = palette();
    let mut label = div()
        .flex()
        .whitespace_nowrap()
        .line_height(px(LABEL_LINE))
        .text_size(px(text::SMALL))
        .font_weight(theme::MEDIUM)
        .text_color(p.text_dim)
        .child(c.label);
    if let Some(arrow) = c.arrow {
        label = label.child(
            div()
                .pl(px(ARROW_GAP))
                .font_weight(theme::REGULAR)
                .text_color(p.text_dim)
                .child(arrow),
        );
    }
    let small = || {
        div()
            .whitespace_nowrap()
            .line_height(px(TOTAL_LINE))
            .text_size(px(text::SMALL))
            .text_color(p.text_dim)
    };
    let cell = div()
        .id(id)
        .role(Role::Button)
        .aria_label(c.accessible)
        .flex()
        .flex_col()
        .justify_center()
        .h_full()
        .px(px(CELL_PAD_X))
        .overflow_hidden()
        .cursor_pointer()
        .hover(move |s| s.bg(p.raised))
        .active(move |s| s.bg(p.select));
    match c.width {
        None => cell
            .flex_1()
            .min_w(px(NAME_MIN_WIDTH))
            .items_start()
            .child(label)
            .children(c.total.map(|total| small().child(total))),
        Some(width) => {
            let slot = c.unit_slot.unwrap_or(layout::UNIT_SLOT);
            let total = c.total.map(|total| {
                let (number, unit) = theme::split_size(&total);
                div().flex().child(small().child(number.to_owned())).child(
                    small()
                        .w(px(slot))
                        .when(slot > 0.0, |d| d.pl(px(UNIT_GAP)))
                        .child(unit.to_owned()),
                )
            });
            cell.flex_none()
                .w(px(width))
                .items_end()
                .child(label)
                .children(total)
        }
    }
}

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

pub(crate) fn expanded(disclosure: Disclosure) -> Option<bool> {
    match disclosure {
        Disclosure::Leaf => None,
        Disclosure::Collapsed => Some(false),
        Disclosure::Expanded => Some(true),
    }
}

pub(crate) fn disclosure_slot(
    disclosure: Disclosure,
    color: Rgba,
    on_toggle: impl Fn(&mut Window, &mut App) + 'static,
) -> Div {
    let overhang = (CHEVRON_HIT_WIDTH - icons::ICON_BOX) / 2.0;
    let slot = div()
        .flex_none()
        .flex()
        .items_center()
        .justify_end()
        .w(px(CHEVRON_HIT_WIDTH - overhang))
        .h_full()
        .ml(px(-overhang));
    if disclosure == Disclosure::Leaf {
        return slot;
    }
    slot.cursor_pointer()
        .on_mouse_down(MouseButton::Left, move |_, window, cx| {
            cx.stop_propagation();
            on_toggle(window, cx);
        })
        .child(match disclosure {
            Disclosure::Expanded => icons::chevron_down(color).into_any_element(),
            _ => icons::chevron(color).into_any_element(),
        })
}

#[derive(Default)]
pub struct TypeAhead {
    prefix: String,
    last: Option<Instant>,
}

impl TypeAhead {
    pub fn find(
        &mut self,
        typed: char,
        now: Instant,
        names: &[Option<&str>],
        current: Option<usize>,
    ) -> Option<usize> {
        if self
            .last
            .is_none_or(|at| now.duration_since(at) >= TYPE_AHEAD_RESET)
        {
            self.prefix.clear();
        }
        self.last = Some(now);
        self.prefix.extend(typed.to_lowercase());
        let first = self.prefix.chars().next()?;
        let repeated = self.prefix.chars().all(|c| c == first);
        let single = first.to_string();
        let (needle, start) = if repeated {
            (single.as_str(), current.map_or(0, |i| i + 1))
        } else {
            (self.prefix.as_str(), current.unwrap_or(0))
        };
        let len = names.len();
        (0..len)
            .map(|n| (start + n) % len)
            .find(|&i| names[i].is_some_and(|name| starts_with_folded(name, needle)))
    }
}

fn starts_with_folded(name: &str, folded_prefix: &str) -> bool {
    let mut name = name.chars().flat_map(char::to_lowercase);
    folded_prefix.chars().all(|c| name.next() == Some(c))
}
