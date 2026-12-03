use gpui::{App, Div, ElementId, Rgba, Role, SharedString, Stateful, Window, div, prelude::*, px};

use crate::columns::ROW_HEIGHT;
use crate::icons;
use crate::selection::{Highlight, RowMark, row_fill};
use crate::table::{CELL_PAD_X, Disclosure, INDENT, NAME_MIN_WIDTH, disclosure_slot};
use crate::theme::{self, palette, radius, space, text};

pub const SECTION_ROW_HEIGHT: f32 = 30.0;
pub const SECTION_COUNT_GAP: f32 = 8.0;

pub struct SectionRow {
    pub name: SharedString,
    pub count: SharedString,
    pub count_color: Option<Rgba>,
    pub disclosure: Disclosure,
    pub selected: bool,
}

pub fn section_row(
    id: impl Into<ElementId>,
    r: SectionRow,
    on_toggle: impl Fn(&mut Window, &mut App) + 'static,
) -> Stateful<Div> {
    let mark = if r.selected { RowMark::Focused } else { RowMark::Plain };
    section_row_marked(id, r, mark, on_toggle)
}

pub fn section_row_marked(
    id: impl Into<ElementId>,
    r: SectionRow,
    mark: RowMark,
    on_toggle: impl Fn(&mut Window, &mut App) + 'static,
) -> Stateful<Div> {
    section_row_glided(id, r, mark, Highlight::default(), on_toggle)
}

pub fn section_row_glided(
    id: impl Into<ElementId>,
    r: SectionRow,
    mark: RowMark,
    highlight: Highlight,
    on_toggle: impl Fn(&mut Window, &mut App) + 'static,
) -> Stateful<Div> {
    let p = palette();
    let filled = matches!(mark, RowMark::Focused | RowMark::Selected);
    let outlined = matches!(mark, RowMark::Focused | RowMark::Cursor);
    let strong = filled.then_some(p.text_strong);
    let chevron = disclosure_slot(r.disclosure, strong.unwrap_or(p.line_strong), on_toggle);
    let label = div()
        .flex_1()
        .min_w(px(NAME_MIN_WIDTH))
        .h_full()
        .flex()
        .items_center()
        .pl(px(CELL_PAD_X))
        .pr(px(CELL_PAD_X))
        .whitespace_nowrap()
        .child(chevron)
        .child(
            div()
                .flex_none()
                .text_size(px(text::BODY))
                .font_weight(theme::STRONG)
                .text_color(p.text_strong)
                .child(r.name.clone()),
        )
        .child(
            div()
                .flex_1()
                .min_w_0()
                .ml(px(SECTION_COUNT_GAP))
                .truncate()
                .text_size(px(text::SMALL))
                .text_color(r.count_color.or(strong).unwrap_or(p.text_dim))
                .child(r.count.clone()),
        );
    let base = div().flex().items_center().size_full().rounded(px(radius::ROW));
    let mut inner = row_fill(base, filled, highlight, "table-section").child(label);
    if outlined {
        inner = inner.child(
            div()
                .absolute()
                .inset_0()
                .rounded(px(radius::ROW))
                .border_1()
                .border_color(p.line_strong),
        );
    }
    let expanded = match r.disclosure {
        Disclosure::Leaf => None,
        Disclosure::Collapsed => Some(false),
        Disclosure::Expanded => Some(true),
    };
    div()
        .id(id)
        .role(Role::TreeItem)
        .aria_label(format!("{}, {}", r.name, r.count))
        .aria_selected(filled)
        .when_some(expanded, |d, e| d.aria_expanded(e))
        .group("table-section")
        .flex_none()
        .w_full()
        .h(px(SECTION_ROW_HEIGHT))
        .px(px(space::ROW_INSET_X))
        .py(px(space::ROW_INSET_Y))
        .bg(p.panel)
        .border_b_1()
        .border_color(p.line)
        .child(inner)
}

pub fn note_row(message: impl Into<SharedString>, depth: usize) -> Div {
    div()
        .flex_none()
        .flex()
        .items_center()
        .w_full()
        .h(px(ROW_HEIGHT))
        .px(px(space::ROW_INSET_X))
        .child(
            div()
                .flex_1()
                .min_w_0()
                .truncate()
                .pl(px(CELL_PAD_X + depth as f32 * INDENT + icons::ICON_BOX))
                .pr(px(CELL_PAD_X))
                .text_color(palette().text_dim)
                .child(message.into()),
        )
}
