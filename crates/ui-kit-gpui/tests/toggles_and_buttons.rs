mod common;

use std::cell::Cell;
use std::rc::Rc;

use common::{app_theme, launch};
use gpui::{TestAppContext, div, prelude::*};
use ui_kit_gpui::{dialog, theme, widgets};

type Count = Rc<Cell<u32>>;

fn counter() -> (Count, Count) {
    let c = Rc::new(Cell::new(0));
    (c.clone(), c)
}

#[gpui::test]
fn disabled_toggles_ignore_clicks_enabled_ones_run(cx: &mut TestAppContext) {
    // TEST_POINT: a disabled checkbox or radio must not run the caller's on_click, while the
    // enabled twin rendered the same way does, so the test proves the click reaches the row.
    let clicks: Vec<(Count, Count)> = (0..4).map(|_| counter()).collect();
    let seen: Vec<Count> = clicks.iter().map(|(a, _)| a.clone()).collect();
    let handlers: Vec<Count> = clicks.into_iter().map(|(_, b)| b).collect();
    let mut ui = launch(cx, 600.0, 400.0, move |_, _| {
        let on = |i: usize| {
            let hit = handlers[i].clone();
            move |_: &gpui::ClickEvent, _: &mut gpui::Window, _: &mut gpui::App| {
                hit.set(hit.get() + 1)
            }
        };
        div()
            .p_8()
            .flex()
            .flex_col()
            .gap_4()
            .child(
                dialog::checkbox_enabled("cb-on", "On", false, true)
                    .debug_selector(|| "cb-on".into())
                    .on_click(on(0)),
            )
            .child(
                dialog::checkbox_enabled("cb-off", "Off", false, false)
                    .debug_selector(|| "cb-off".into())
                    .on_click(on(1)),
            )
            .child(
                dialog::radio_enabled("rd-on", "On", false, true)
                    .debug_selector(|| "rd-on".into())
                    .on_click(on(2)),
            )
            .child(
                dialog::radio_enabled("rd-off", "Off", false, false)
                    .debug_selector(|| "rd-off".into())
                    .on_click(on(3)),
            )
            .into_any_element()
    });
    for name in ["cb-on", "cb-off", "rd-on", "rd-off"] {
        ui.click(name);
    }
    let counts: Vec<u32> = seen.iter().map(|c| c.get()).collect();
    assert_eq!(
        counts,
        vec![1, 0, 1, 0],
        "clicks seen by [checkbox on, checkbox off, radio on, radio off]"
    );
}

#[gpui::test]
fn quiet_button_is_control_height_like_a_normal_button(cx: &mut TestAppContext) {
    // TEST_POINT: the quiet button lines up with normal buttons in a toolbar row only if both are
    // exactly CONTROL_HEIGHT tall.
    let mut ui = launch(cx, 600.0, 200.0, |_, _| {
        div()
            .p_8()
            .flex()
            .items_start()
            .gap_4()
            .child(widgets::button("normal", "Normal", true).debug_selector(|| "normal".into()))
            .child(widgets::quiet_button("quiet", "Quiet", true).debug_selector(|| "quiet".into()))
            .into_any_element()
    });
    let normal = ui.must("normal").size.height;
    let quiet = ui.must("quiet").size.height;
    assert_eq!(
        f32::from(quiet),
        theme::space::CONTROL_HEIGHT,
        "quiet button height"
    );
    assert_eq!(quiet, normal, "quiet vs normal button height");
}

#[test]
fn control_edges_meet_non_text_contrast_on_every_surface() {
    // TEST_POINT: checkbox and radio edges are drawn in line_strong, and WCAG 1.4.11 needs 3:1 for
    // a control's boundary on each surface it sits on.
    for (mode, p) in [
        ("dark", app_theme::PALETTE),
        ("light", app_theme::LIGHT_PALETTE),
    ] {
        for (name, surface) in [
            ("canvas", p.canvas),
            ("panel", p.panel),
            ("popover", p.popover),
        ] {
            let ratio = theme::contrast(p.line_strong, surface);
            assert!(
                ratio >= 3.0,
                "{mode} line_strong on {name} contrast is {ratio:.2}, needs >= 3.0"
            );
        }
    }
}
