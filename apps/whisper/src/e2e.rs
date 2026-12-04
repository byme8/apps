use std::ffi::OsString;

use gpui::{
    Context, Entity, IntoElement, Pixels, Render, TestAppContext, VisualTestContext, Window, px,
    size,
};
use ui_kit_gpui::inspect;

use crate::{fixture, root, setup};

#[cfg(not(debug_assertions))]
compile_error!("e2e tests need a debug build: gpui's debug_selector is a no-op in release");

const PAGE_MAX: f32 = 760.0;
const PAGE_PAD: f32 = 24.0;
const TOLERANCE: f32 = 0.5;

struct Host(Entity<fixture::Stage>);

impl Render for Host {
    fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
        self.0.clone()
    }
}

fn section_edges(cx: &mut TestAppContext, width: f32) -> (f32, f32) {
    ui_kit_gpui::snapshot::enable_for_harness();
    cx.update(setup);
    let window = cx.open_window(size(px(width), px(800.0)), |window, cx| {
        Host(root(
            vec![OsString::from("--window"), OsString::from("settings")],
            window,
            cx,
        ))
    });
    let mut cx = VisualTestContext::from_window(window.into(), cx);
    cx.run_until_parked();
    cx.update(|window, _| window.refresh());
    cx.run_until_parked();
    let entry = cx.update(|_, cx| {
        inspect::entries(cx)
            .iter()
            .find(|e| e.name == "models")
            .map(|e| e.bounds)
    });
    let bounds = entry.expect("the models section is registered with the inspector");
    let left: Pixels = bounds.left();
    let right: Pixels = px(width) - bounds.right();
    (f32::from(left), f32::from(right))
}

#[gpui::test]
fn settings_page_is_centred_in_a_wide_window(cx: &mut TestAppContext) {
    // TEST_POINT: in a window wider than PAGE_MAX the page's content has equal space on both sides and is capped at PAGE_MAX.
    let width = 1300.0;
    let (left, right) = section_edges(cx, width);
    assert!(
        (left - right).abs() <= TOLERANCE,
        "left space {left}, right space {right}"
    );
    let expected = (width - PAGE_MAX) / 2.0 + PAGE_PAD;
    assert!(
        (left - expected).abs() <= TOLERANCE,
        "left space {left}, expected {expected}"
    );
}

#[gpui::test]
fn settings_page_fills_a_narrow_window(cx: &mut TestAppContext) {
    // TEST_POINT: in a window narrower than PAGE_MAX the page's content fills the width, leaving only the page padding on each side.
    let (left, right) = section_edges(cx, 600.0);
    assert!((left - PAGE_PAD).abs() <= TOLERANCE, "left space {left}");
    assert!((right - PAGE_PAD).abs() <= TOLERANCE, "right space {right}");
}
