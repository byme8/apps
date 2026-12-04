use gpui::{App, Div, ElementId, Rgba, Role, SharedString, Stateful, Window, div, prelude::*, px};

use crate::columns::ROW_HEIGHT;
use crate::icons;
use crate::selection::{Highlight, RowMark};
use crate::table::{CELL_PAD_X, Disclosure, INDENT, RowShell, disclosure_slot, expanded, row_shell};
use crate::theme::{self, palette, space, text};

pub const SECTION_ROW_HEIGHT: f32 = 30.0;
pub const SECTION_COUNT_GAP: f32 = 8.0;

pub struct SectionRow {
    pub name: SharedString,
    pub count: SharedString,
    pub count_color: Option<Rgba>,
    pub disclosure: Disclosure,
    pub selected: bool,
    pub name_min_width: f32,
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
    let strong = filled.then_some(p.text_strong);
    let chevron = disclosure_slot(r.disclosure, strong.unwrap_or(p.line_strong), on_toggle);
    let label = div()
        .flex_1()
        .min_w(px(r.name_min_width))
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
    let shell = RowShell {
        height: SECTION_ROW_HEIGHT,
        group: "table-section",
        mark,
        highlight,
    };
    row_shell(id, shell, [label.into_any_element()])
        .role(Role::TreeItem)
        .aria_label(format!("{}, {}", r.name, r.count))
        .aria_selected(filled)
        .when_some(expanded(r.disclosure), |d, e| d.aria_expanded(e))
        .bg(p.panel)
        .border_b_1()
        .border_color(p.line)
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
