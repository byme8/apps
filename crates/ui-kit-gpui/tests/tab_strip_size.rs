mod common;

use common::launch;
use gpui::{ScrollHandle, TestAppContext, div, prelude::*};
use ui_kit_gpui::inspect::{self, InspectExt};
use ui_kit_gpui::snapshot;
use ui_kit_gpui::tabs::{TAB_HEIGHT, TAB_STRIP_HEIGHT, TALL_TAB_HEIGHT, Tab, TabStrip};

fn tab() -> Tab {
    Tab {
        key: "one".into(),
        title: "one".into(),
        detail: None,
        tooltip: "one".into(),
        preview: false,
        pinned: false,
        dirty: false,
        icon: None,
    }
}

fn heights(cx: &mut TestAppContext, is_tall: bool) -> (f32, f32) {
    snapshot::enable_for_harness();
    let scroll = ScrollHandle::new();
    let ui = launch(cx, 400.0, 200.0, move |_, cx| {
        inspect::begin_frame(true, cx);
        let strip = TabStrip::new("strip", vec![tab()], Some(0), scroll.clone());
        let strip = if is_tall { strip.tall() } else { strip };
        div().child(strip.inspect_as("strip")).into_any_element()
    });
    ui.cx.update(|_, cx| {
        let height = |name: &str| {
            let entry = inspect::entries(cx).iter().find(|e| e.name == name);
            f32::from(entry.expect(name).bounds.size.height)
        };
        (height("strip"), height("tab \"one\""))
    })
}

#[gpui::test]
fn a_strip_has_compact_tabs_by_default(cx: &mut TestAppContext) {
    // TEST_POINT: Git's editor tabs must not change because Harness wanted larger ones.
    assert_eq!(heights(cx, false), (TAB_STRIP_HEIGHT, TAB_HEIGHT));
    assert_eq!((TAB_STRIP_HEIGHT, TAB_HEIGHT), (32.0, 24.0));
}

#[gpui::test]
fn a_tall_strip_has_tall_tabs(cx: &mut TestAppContext) {
    // TEST_POINT: the tall top row needs tabs that fill the strip.
    assert_eq!(heights(cx, true), (TAB_STRIP_HEIGHT, TALL_TAB_HEIGHT));
    assert_eq!(TALL_TAB_HEIGHT, 32.0);
}
