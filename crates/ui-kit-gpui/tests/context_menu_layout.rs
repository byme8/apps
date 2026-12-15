mod common;

use std::cell::{Cell, RefCell};
use std::rc::Rc;

use common::{Ui, contains, launch};
use gpui::{AppContext, Bounds, Entity, Pixels, TestAppContext, div, point, prelude::*, px};
use ui_kit_gpui::menu::{ContextMenu, MenuItem};
use ui_kit_gpui::theme::space;

const ITEMS: usize = 30;
const LAST_ENABLED: usize = ITEMS - 2;

type Slot = Rc<RefCell<Option<Entity<ContextMenu>>>>;

fn open(
    cx: &mut TestAppContext,
    width: f32,
    height: f32,
    items: impl FnOnce() -> Vec<MenuItem>,
) -> Ui<'_> {
    let slot: Slot = Rc::default();
    let shown = slot.clone();
    let mut ui = launch(cx, width, height, move |_, _| {
        div()
            .size_full()
            .children(shown.borrow().clone())
            .into_any_element()
    });
    let items = items();
    let menu = ui.cx.update(|window, cx| {
        cx.new(|cx| ContextMenu::new(point(px(20.0), px(20.0)), items, window, cx))
    });
    *slot.borrow_mut() = Some(menu);
    ui.frame();
    ui
}

fn inset(b: Bounds<Pixels>, by: f32) -> Bounds<Pixels> {
    Bounds::from_corners(
        point(b.left() + px(by), b.top() + px(by)),
        point(b.right() - px(by), b.bottom() - px(by)),
    )
}

#[gpui::test]
fn long_menu_fits_the_window_and_end_scrolls_to_the_last_item(cx: &mut TestAppContext) {
    // TEST_POINT: a menu taller than a small window must stay on screen (inside MENU_MARGIN) and
    // scroll, and End must both pick the last enabled item and bring its row into view.
    let picked = Rc::new(Cell::new(None));
    let record = picked.clone();
    let mut ui = open(cx, 320.0, 240.0, move || {
        (0..ITEMS)
            .map(|i| {
                let record = record.clone();
                MenuItem::action(format!("Item {i}"), i != ITEMS - 1, move |_, _| {
                    record.set(Some(i))
                })
            })
            .collect()
    });
    let window = ui.window_bounds();
    let panel = ui.must("menu panel []");
    assert!(
        contains(inset(window, space::MENU_MARGIN), panel),
        "panel {panel:?} is not inside window {window:?} minus MENU_MARGIN"
    );
    let last = format!("menu Item {LAST_ENABLED}");
    let before = ui.must(&last);
    assert!(
        !contains(panel, before),
        "fixture too short: last row {before:?} already visible in {panel:?}"
    );
    ui.press("end");
    let panel = ui.must("menu panel []");
    let row = ui.must(&last);
    assert!(
        contains(panel, row),
        "after End, row {row:?} is not inside panel {panel:?}"
    );
    ui.press("enter");
    assert_eq!(picked.get(), Some(LAST_ENABLED), "item confirmed after End");
}

#[gpui::test]
fn labels_line_up_with_and_without_check_marks(cx: &mut TestAppContext) {
    // TEST_POINT: in a menu with any check item, every label is indented by the same check
    // column, so checked, unchecked and plain rows read as one aligned list.
    let mut ui = open(cx, 600.0, 400.0, || {
        vec![
            MenuItem::action("Checked", true, |_, _| {}).checked(true),
            MenuItem::action("Unchecked", true, |_, _| {}).checked(false),
            MenuItem::action("Plain", true, |_, _| {}),
            MenuItem::action("Dimmed", false, |_, _| {}).checked(true),
        ]
    });
    let xs: Vec<(String, Pixels)> = ["Checked", "Unchecked", "Plain", "Dimmed"]
        .into_iter()
        .map(|name| {
            (
                name.to_owned(),
                ui.must(&format!("menu label {name}")).left(),
            )
        })
        .collect();
    let first = xs[0].1;
    assert!(
        xs.iter().all(|(_, x)| *x == first),
        "label x positions differ: {xs:?}"
    );
}
