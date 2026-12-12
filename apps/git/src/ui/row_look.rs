use std::time::Instant;

use gpui::{Div, ElementId, Role, SharedString, Stateful, Window, div, prelude::*, px};
use ui_kit_gpui::columns::ROW_HEIGHT;
use ui_kit_gpui::icons::ICON_BOX;
use ui_kit_gpui::selection::{Glide, Highlight, RowMark, row_fill_mark};
use ui_kit_gpui::status_cell::{FileStatus, StatusCell};
use ui_kit_gpui::table::{CELL_PAD_X, INDENT};
use ui_kit_gpui::theme::{radius, space};
use ui_kit_gpui::widgets::tip;

use super::changes::Group;
use crate::git::status::Entry;

pub fn highlight(
    glide: &mut Glide,
    focused: Option<usize>,
    row: usize,
    window: &mut Window,
) -> Highlight {
    let now = Instant::now();
    glide.follow(focused, now);
    if glide.moving(now) {
        window.request_animation_frame();
    }
    glide.highlight(row, now)
}

pub fn mark(selected: bool, focused: bool) -> RowMark {
    match (selected, focused) {
        (true, true) => RowMark::Focused,
        (true, false) => RowMark::Selected,
        (false, _) => RowMark::Plain,
    }
}

pub fn status_tree_row(
    id: impl Into<ElementId>,
    depth: usize,
    cell: StatusCell,
    label: SharedString,
    selected: bool,
    focused: bool,
    tooltip: SharedString,
) -> Stateful<Div> {
    let base = div()
        .flex()
        .items_center()
        .size_full()
        .rounded(px(radius::ROW))
        .pl(px(CELL_PAD_X + depth as f32 * INDENT + ICON_BOX))
        .pr(px(CELL_PAD_X));
    let inner = row_fill_mark(
        base,
        mark(selected, focused),
        Highlight::default(),
        "table-row",
    )
    .child(cell);
    div()
        .id(id)
        .role(Role::TreeItem)
        .aria_label(label)
        .aria_selected(selected)
        .group("table-row")
        .flex_none()
        .w_full()
        .h(px(ROW_HEIGHT))
        .px(px(space::ROW_INSET_X))
        .py(px(space::ROW_INSET_Y))
        .hoverable_tooltip(tip(tooltip))
        .child(inner)
}

pub fn file_status(letter: char) -> FileStatus {
    match letter {
        'C' => FileStatus::Renamed,
        '?' => FileStatus::Untracked,
        c => FileStatus::from_letter(c).unwrap_or(FileStatus::Modified),
    }
}

pub fn change_status(group: Group, e: &Entry) -> FileStatus {
    match group {
        Group::Untracked => FileStatus::Untracked,
        Group::Conflicts => FileStatus::Conflict,
        Group::Staged => file_status(e.index),
        Group::Changes => file_status(e.work),
    }
}

pub fn split_path(path: &str) -> (&str, &str) {
    path.rsplit_once('/').unwrap_or(("", path))
}
