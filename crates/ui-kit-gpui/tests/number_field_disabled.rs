mod common;

use std::cell::RefCell;
use std::rc::Rc;

use common::{Ui, launch};
use gpui::{AppContext, Entity, TestAppContext, div, prelude::*};
use ui_kit_gpui::number_field::NumberField;

const START: f64 = 7.0;

fn format(v: f64) -> String {
    format!("{v}")
}

fn parse(s: &str) -> Option<f64> {
    s.trim().parse().ok()
}

fn open(cx: &mut TestAppContext, disabled: bool) -> (Ui<'_>, Entity<NumberField>) {
    let slot: Rc<RefCell<Option<Entity<NumberField>>>> = Rc::default();
    let made = slot.clone();
    let mut ui = launch(cx, 400.0, 200.0, move |window, cx| {
        let field = made
            .borrow_mut()
            .get_or_insert_with(|| {
                cx.new(|cx| {
                    NumberField::new(START, 0.0..=100.0, 1.0, format, parse, window, cx)
                        .disabled(disabled, cx)
                })
            })
            .clone();
        div()
            .p_8()
            .w_64()
            .child(div().debug_selector(|| "number".into()).child(field))
            .into_any_element()
    });
    ui.frame();
    let field = slot
        .borrow()
        .clone()
        .expect("number field was created on first render");
    (ui, field)
}

fn value(ui: &mut Ui, field: &Entity<NumberField>) -> (f64, bool) {
    ui.cx.update(|_, cx| {
        let f = field.read(cx);
        (f.value(), f.is_editing())
    })
}

#[gpui::test]
fn enabled_number_field_takes_a_typed_value(cx: &mut TestAppContext) {
    // TEST_POINT: control for the disabled tests below: the same click, typing and Enter do change
    // an enabled field, so their "unchanged" results are not an artefact of the harness.
    let (mut ui, field) = open(cx, false);
    ui.click("number");
    assert_eq!(
        value(&mut ui, &field),
        (START, true),
        "click starts an edit"
    );
    ui.cx.simulate_input("42");
    ui.press("enter");
    assert_eq!(
        value(&mut ui, &field),
        (42.0, false),
        "typed value committed"
    );
}

#[gpui::test]
fn typing_into_a_disabled_number_field_changes_nothing(cx: &mut TestAppContext) {
    // TEST_POINT: a disabled number field must neither start an edit on click or digit keys nor
    // accept a typed value.
    let (mut ui, field) = open(cx, true);
    ui.click("number");
    ui.press("4 2 enter");
    ui.cx.simulate_input("42");
    ui.press("enter");
    assert_eq!(
        value(&mut ui, &field),
        (START, false),
        "value and editing after typing"
    );
}

#[gpui::test]
fn disabling_mid_edit_ends_the_edit_and_discards_the_text(cx: &mut TestAppContext) {
    // TEST_POINT: the intended behaviour when the app disables a field the user is typing in: the
    // edit ends, and the typed text is thrown away rather than committed.
    let (mut ui, field) = open(cx, false);
    ui.click("number");
    ui.cx.simulate_input("42");
    ui.cx.run_until_parked();
    assert_eq!(
        value(&mut ui, &field),
        (START, true),
        "editing with uncommitted text"
    );
    let f = field.clone();
    ui.cx
        .update(|window, cx| f.update(cx, |f, cx| f.set_disabled(true, window, cx)));
    ui.frame();
    ui.frame();
    assert_eq!(
        value(&mut ui, &field),
        (START, false),
        "value and editing after disabling"
    );
    ui.press("enter");
    assert_eq!(
        value(&mut ui, &field),
        (START, false),
        "Enter after disabling"
    );
}
