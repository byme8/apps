use std::ops::Range;

use gpui::{AnyElement, ClickEvent, Context, SharedString, prelude::*};

use super::Col;
use super::menu::{Menu, open_menu};
use crate::app::{Action, DiskView};
use crate::ops::format_size;
use crate::state::AppState;
use crate::theme::layout;
use crate::tree::{NodeId, Tree};
use ui_kit_gpui::columns as kit;
use ui_kit_gpui::inspect::InspectExt;

pub(super) fn header(
    state: &AppState,
    tree: &Tree,
    c: Col,
    cx: &mut Context<DiskView>,
) -> AnyElement {
    let pnode = tree.get(c.parent);
    let mode = state.sort_mode(c.parent);
    let title: SharedString = if pnode.parent.is_none() {
        tree.root_path.display().to_string().into()
    } else {
        pnode.name.clone().into()
    };
    let tip: SharedString = format!(
        "Sorted by {}. Click to sort by {}.",
        mode.describe(),
        mode.next().describe()
    )
    .into();
    let label = format!("{title}, sorted by {}", mode.describe());
    let mut el = kit::header(
        ("header", c.parent),
        title,
        mode.label(),
        &format_size(pnode.size),
        tip,
    )
    .aria_label(label);
    if c.live {
        let folder = c.parent;
        el = el.on_click(cx.listener(move |view, ev: &ClickEvent, _, cx| {
            if ev.standard_click() {
                view.dispatch(
                    Action::CycleSort {
                        folder,
                        reveal_focus: false,
                    },
                    cx,
                );
            }
        }));
    }
    el.inspect_as("column header").into_any_element()
}

pub(super) fn rows(
    state: &AppState,
    c: Col,
    range: Range<usize>,
    cx: &mut Context<DiskView>,
) -> Vec<AnyElement> {
    let Some(tree) = &state.tree else {
        return Vec::new();
    };
    if !tree.is_alive(c.parent) {
        return Vec::new();
    }
    let children = state.children(c.parent);
    range
        .filter_map(|i| children.get(i).map(|&id| row(state, tree, c, i, id, cx)))
        .collect()
}

fn row(
    state: &AppState,
    tree: &Tree,
    c: Col,
    index: usize,
    id: NodeId,
    cx: &mut Context<DiskView>,
) -> AnyElement {
    let node = tree.get(id);
    let share = if c.parent_size > 0 {
        node.size as f32 / c.parent_size as f32
    } else {
        0.0
    };
    let look = kit::Row {
        name: node.name.clone().into(),
        size: format_size(node.size).into(),
        share,
        grow: c.grow,
        is_dir: node.is_dir,
        unreadable: node.error,
        selected: c.selected == Some(id),
        column_focused: c.focused,
        marked: state.marked.contains(&id),
        mark_progress: state.mark_progress(id),
        highlight: c.highlight.map(|y| y - index as f32 * layout::ROW_HEIGHT),
    };
    let mut el = kit::row(("row", id), look).debug_selector(|| format!("row {}", node.name));

    if c.live {
        let col = c.index;
        let parent = c.parent;
        let is_dir = node.is_dir;
        el = el
            .on_click(cx.listener(move |view, ev: &ClickEvent, _, cx| {
                if !ev.standard_click() {
                    return;
                }
                view.dispatch(Action::Select { col, id }, cx);
                if ev.click_count() == 2 {
                    let open = if is_dir {
                        Action::FocusHere(id)
                    } else {
                        Action::Open(id)
                    };
                    view.dispatch(open, cx);
                }
            }))
            .on_aux_click(cx.listener(move |view, ev: &ClickEvent, _, cx| {
                if ev.is_secondary() {
                    let menu = Menu {
                        col,
                        parent,
                        id,
                        at: ev.position(),
                    };
                    view.dispatch(Action::Select { col, id }, cx);
                    open_menu(view, menu, cx);
                }
            }));
    }
    el.inspect_as("row").into_any_element()
}
