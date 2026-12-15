mod common;

use std::cell::RefCell;
use std::rc::Rc;

use common::{Ui, launch};
use gpui::{AppContext, Entity, TestAppContext, div, prelude::*};
use ui_kit_gpui::filter_list::{FilterItem, FilterList, FilterListEvent};

const NAMES: [&str; 6] = [
    "main",
    "develop",
    "feature/a",
    "feature/b",
    "release",
    "hotfix",
];

fn open(
    cx: &mut TestAppContext,
) -> (
    Ui<'_>,
    Entity<FilterList>,
    Rc<RefCell<Vec<FilterListEvent>>>,
) {
    let items: Vec<FilterItem> = NAMES
        .iter()
        .map(|&n| {
            FilterItem::new(n)
                .disabled(n == "main")
                .trailing(if n == "main" { "current" } else { "" })
        })
        .collect();
    let list = cx.new(|cx| FilterList::new("Find a branch", cx).with_items(items, cx));
    let seen = Rc::new(RefCell::new(Vec::new()));
    let log = seen.clone();
    let sub = cx.update(|cx| {
        cx.subscribe(&list, move |_, e: &FilterListEvent, _| {
            log.borrow_mut().push(*e)
        })
    });
    cx.update(|_| std::mem::forget(sub));
    let shown = list.clone();
    let ui = launch(cx, 600.0, 500.0, move |_, _| {
        div().p_8().child(shown.clone()).into_any_element()
    });
    let focus = list.clone();
    ui.cx
        .update(|window, cx| focus.update(cx, |l, cx| l.focus(window, cx)));
    ui.cx.run_until_parked();
    (ui, list, seen)
}

fn selected(ui: &mut Ui, list: &Entity<FilterList>) -> Option<&'static str> {
    ui.cx
        .update(|_, cx| list.read(cx).selected().map(|i| NAMES[i]))
}

#[gpui::test]
fn keys_move_the_selection_and_skip_disabled_rows(cx: &mut TestAppContext) {
    // TEST_POINT: the first row is disabled (the current branch), so the list starts on the
    // second, Up cannot land on it, Down stops at the end, and Home and End reach the ends.
    let (mut ui, list, _) = open(cx);
    assert_eq!(
        selected(&mut ui, &list),
        Some("develop"),
        "initial selection"
    );
    ui.press("up");
    assert_eq!(
        selected(&mut ui, &list),
        Some("develop"),
        "Up onto a disabled row"
    );
    ui.press("down down");
    assert_eq!(selected(&mut ui, &list), Some("feature/b"), "two Downs");
    ui.press("end");
    assert_eq!(selected(&mut ui, &list), Some("hotfix"), "End");
    ui.press("down");
    assert_eq!(
        selected(&mut ui, &list),
        Some("hotfix"),
        "Down past the end"
    );
    ui.press("home");
    assert_eq!(
        selected(&mut ui, &list),
        Some("develop"),
        "Home skips the disabled first row"
    );
}

#[gpui::test]
fn enter_chooses_the_selected_row_and_escape_dismisses(cx: &mut TestAppContext) {
    // TEST_POINT: Enter reports the highlighted row, not the first match, which is the bug the
    // Git picker had; Escape reports a dismissal.
    let (mut ui, list, seen) = open(cx);
    ui.press("down down enter");
    let want = NAMES.iter().position(|&n| n == "feature/b").unwrap();
    assert_eq!(seen.borrow().last(), Some(&FilterListEvent::Chosen(want)));
    ui.press("escape");
    assert_eq!(seen.borrow().last(), Some(&FilterListEvent::Dismissed));
    let _ = list;
}

#[test]
fn the_highlight_glides_between_rows_in_80_ms() {
    // TEST_POINT: halfway through a move the band straddles both rows and the target row hides
    // its own fill; after 80 ms everything is settled again.
    use std::time::{Duration, Instant};
    use ui_kit_gpui::selection::{Glide, Highlight};
    let start = Instant::now();
    let mut glide = Glide::default();
    glide.follow(Some(2), start);
    assert_eq!(
        glide.highlight(2, start),
        Highlight::default(),
        "the first focus does not glide"
    );
    glide.follow(Some(3), start);
    let mid = glide.highlight(3, start + Duration::from_millis(20));
    assert!(
        mid.hide_fill && mid.band.is_some_and(|b| b < 0.0 && b > -1.0),
        "target row mid-glide: {mid:?}"
    );
    assert!(
        glide
            .highlight(2, start + Duration::from_millis(20))
            .band
            .is_some(),
        "old row mid-glide"
    );
    assert_eq!(
        glide.highlight(3, start + Duration::from_millis(80)),
        Highlight::default(),
        "settled"
    );
}

#[gpui::test]
fn replacing_the_items_keeps_the_selection_by_key(cx: &mut TestAppContext) {
    // TEST_POINT: set_items keeps the same item selected when it moved to another index, and
    // falls back to the first enabled row when it is gone.
    let (mut ui, list, _) = open(cx);
    ui.press("down down");
    assert_eq!(selected(&mut ui, &list), Some("feature/b"));
    let reordered: Vec<FilterItem> = ["feature/b", "main", "develop"]
        .iter()
        .map(|&n| FilterItem::new(n))
        .collect();
    ui.cx
        .update(|_, cx| list.update(cx, |l, cx| l.set_items(reordered, cx)));
    let label = ui.cx.update(|_, cx| {
        let l = list.read(cx);
        l.selected().map(|i| (i, l.shown().len()))
    });
    assert_eq!(
        label,
        Some((0, 3)),
        "feature/b moved to index 0 and stays selected"
    );
    let other: Vec<FilterItem> = ["zeta", "eta"]
        .iter()
        .map(|&n| FilterItem::new(n))
        .collect();
    ui.cx
        .update(|_, cx| list.update(cx, |l, cx| l.set_items(other, cx)));
    let at = ui.cx.update(|_, cx| list.read(cx).selected());
    assert_eq!(at, Some(0), "falls back to the first row");
}

#[gpui::test]
fn filtering_keeps_a_valid_selection(cx: &mut TestAppContext) {
    // TEST_POINT: a selected row that still matches stays selected; one that is filtered out
    // hands the selection to the first enabled match; no match leaves nothing to choose.
    let (mut ui, list, seen) = open(cx);
    ui.press("down down");
    assert_eq!(selected(&mut ui, &list), Some("feature/b"));
    ui.cx.simulate_input("feat");
    ui.cx.run_until_parked();
    assert_eq!(
        selected(&mut ui, &list),
        Some("feature/b"),
        "kept while it still matches"
    );
    ui.cx.simulate_input("ure/a");
    ui.cx.run_until_parked();
    assert_eq!(
        selected(&mut ui, &list),
        Some("feature/a"),
        "moved to the only match"
    );
    ui.cx.simulate_input("zzz");
    ui.cx.run_until_parked();
    assert_eq!(selected(&mut ui, &list), None, "no match");
    let before = seen.borrow().len();
    ui.press("enter");
    assert_eq!(
        seen.borrow().len(),
        before,
        "Enter with nothing selected chose something"
    );
}
