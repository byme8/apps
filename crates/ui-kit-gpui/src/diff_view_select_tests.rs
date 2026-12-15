use gpui::{AppContext, TestAppContext};

use super::{Column, DiffSelection, TextPoint};
use crate::diff_view::DiffView;
use crate::diff_view_model::{DiffMode, Side};

fn lines(
    cx: &mut TestAppContext,
    column: Column,
    anchor: (u32, usize),
    head: (u32, usize),
) -> Option<(Side, u32, u32)> {
    let view = cx.new(DiffView::new);
    view.update(cx, |v, cx| {
        v.set_texts("a\nb\nc\n", "a\nB\nc\nd\n", cx);
        v.set_mode(DiffMode::SideBySide, cx);
        v.select.selection = Some(DiffSelection {
            column,
            anchor: TextPoint {
                row: anchor.0,
                offset: anchor.1,
            },
            head: TextPoint {
                row: head.0,
                offset: head.1,
            },
        });
        v.selected_lines()
    })
}

#[gpui::test]
fn selected_lines_maps_rows_to_file_lines(cx: &mut TestAppContext) {
    assert_eq!(
        lines(cx, Column::New, (1, 0), (3, 1)),
        Some((Side::New, 2, 4))
    );
    assert_eq!(
        lines(cx, Column::New, (3, 1), (1, 0)),
        Some((Side::New, 2, 4))
    );
}

#[gpui::test]
fn selected_lines_skips_rows_missing_on_the_selected_side(cx: &mut TestAppContext) {
    assert_eq!(
        lines(cx, Column::Old, (1, 0), (3, 1)),
        Some((Side::Old, 2, 3))
    );
}

#[gpui::test]
fn selected_lines_ignores_a_last_row_selected_only_at_its_start(cx: &mut TestAppContext) {
    assert_eq!(
        lines(cx, Column::New, (1, 0), (3, 0)),
        Some((Side::New, 2, 3))
    );
}

#[gpui::test]
fn the_release_point_shows_only_for_a_finished_non_empty_selection(cx: &mut TestAppContext) {
    let view = cx.new(DiffView::new);
    let at = gpui::point(gpui::px(40.0), gpui::px(60.0));
    let mut released = |selection, dragging| {
        view.update(cx, |v, cx| {
            v.set_texts("a\nb\n", "a\nB\n", cx);
            v.select.selection = selection;
            v.select.dragging = dragging;
            v.select.released = Some(at);
            v.selection_released_at()
        })
    };
    let point = |row, offset| TextPoint { row, offset };
    let some = Some(DiffSelection {
        column: Column::New,
        anchor: point(0, 0),
        head: point(1, 1),
    });
    let empty = Some(DiffSelection {
        column: Column::New,
        anchor: point(1, 1),
        head: point(1, 1),
    });
    assert_eq!(released(some, false), Some(at));
    assert_eq!(released(some, true), None);
    assert_eq!(released(empty, false), None);
    assert_eq!(released(None, false), None);
}

#[gpui::test]
fn selected_span_gives_file_positions_of_the_selection_ends(cx: &mut TestAppContext) {
    let view = cx.new(DiffView::new);
    let span = view.update(cx, |v, cx| {
        v.set_texts("a\nb\nc\n", "a\nB\nc\nd\n", cx);
        v.set_mode(DiffMode::SideBySide, cx);
        v.select.selection = Some(DiffSelection {
            column: Column::New,
            anchor: TextPoint { row: 0, offset: 1 },
            head: TextPoint { row: 2, offset: 1 },
        });
        v.selected_span()
    });
    assert_eq!(span, Some((Side::New, (0, 1), (2, 1))));
}

#[gpui::test]
fn selected_lines_is_none_for_an_empty_selection(cx: &mut TestAppContext) {
    assert_eq!(lines(cx, Column::New, (1, 1), (1, 1)), None);
}
