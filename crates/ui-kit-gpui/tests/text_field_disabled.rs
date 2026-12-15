mod common;

use common::{Ui, launch};
use gpui::{AppContext, Entity, FocusHandle, TestAppContext, div, prelude::*};
use ui_kit_gpui::focus;
use ui_kit_gpui::text_field::TextField;

struct Fields {
    on: Entity<TextField>,
    off: Entity<TextField>,
    home: FocusHandle,
}

fn open(cx: &mut TestAppContext) -> (Ui<'_>, Fields) {
    let on = cx.new(|cx| TextField::new(cx).with_text("on"));
    let off = cx.new(|cx| TextField::new(cx).with_text("off").disabled(true));
    let home = cx.update(|cx| cx.focus_handle());
    let fields = Fields {
        on: on.clone(),
        off: off.clone(),
        home: home.clone(),
    };
    let ui = launch(cx, 600.0, 300.0, move |_, _| {
        focus::focus_home(div().track_focus(&home), &home)
            .p_8()
            .flex()
            .flex_col()
            .gap_4()
            .child(div().debug_selector(|| "field-on".into()).child(on.clone()))
            .child(
                div()
                    .debug_selector(|| "field-off".into())
                    .child(off.clone()),
            )
            .into_any_element()
    });
    (ui, fields)
}

fn text(ui: &mut Ui, field: &Entity<TextField>) -> String {
    ui.cx.update(|_, cx| field.read(cx).text().to_owned())
}

fn focused(ui: &mut Ui, field: &Entity<TextField>) -> bool {
    ui.cx.update(|window, cx| field.read(cx).is_focused(window))
}

#[gpui::test]
fn typing_into_a_disabled_field_changes_nothing(cx: &mut TestAppContext) {
    // TEST_POINT: a disabled field registers no input handler and no edit actions, so neither a
    // click-then-type nor a backspace edits it; the enabled twin proves the same input edits.
    let (mut ui, f) = open(cx);
    ui.click("field-on");
    ui.press("backspace backspace");
    ui.cx.simulate_input("xy");
    ui.cx.run_until_parked();
    assert_eq!(
        text(&mut ui, &f.on),
        "xy",
        "enabled field text after typing"
    );
    ui.click("field-off");
    ui.press("backspace");
    ui.cx.simulate_input("xy");
    ui.cx.run_until_parked();
    assert_eq!(
        text(&mut ui, &f.off),
        "off",
        "disabled field text after typing"
    );
    assert!(
        !focused(&mut ui, &f.off),
        "a click must not focus a disabled field"
    );
}

#[gpui::test]
fn focus_on_a_disabled_field_does_nothing(cx: &mut TestAppContext) {
    // TEST_POINT: `TextField::focus` is how callers move focus programmatically; it must skip a
    // disabled field instead of parking focus where no key does anything.
    let (mut ui, f) = open(cx);
    let off = f.off.clone();
    ui.cx
        .update(|window, cx| off.update(cx, |field, cx| field.focus(window, cx)));
    ui.frame();
    assert!(!focused(&mut ui, &f.off), "disabled field took focus");
    let on = f.on.clone();
    ui.cx
        .update(|window, cx| on.update(cx, |field, cx| field.focus(window, cx)));
    ui.frame();
    assert!(focused(&mut ui, &f.on), "enabled field did not take focus");
}

#[gpui::test]
fn disabling_a_focused_field_moves_focus_home(cx: &mut TestAppContext) {
    // TEST_POINT: when the app disables the field the user is typing in, focus must leave it on
    // the next frame (to the focus home) so the keyboard is not stuck on a dead control.
    let (mut ui, f) = open(cx);
    ui.click("field-on");
    assert!(focused(&mut ui, &f.on), "click focused the enabled field");
    let on = f.on.clone();
    ui.cx
        .update(|_, cx| on.update(cx, |field, cx| field.set_disabled(true, cx)));
    ui.frame();
    ui.frame();
    assert!(!focused(&mut ui, &f.on), "disabled field kept focus");
    let home = f.home.clone();
    assert!(
        ui.cx.update(|window, _| home.is_focused(window)),
        "focus did not move to the focus home"
    );
    ui.cx.simulate_input("z");
    ui.cx.run_until_parked();
    assert_eq!(
        text(&mut ui, &f.on),
        "on",
        "typing after disabling edited the field"
    );
}
