mod common;

use std::cell::{Cell, RefCell};
use std::rc::Rc;

use common::{Ui, launch};
use gpui::{
    AppContext, ClipboardItem, Entity, KeyBinding, TestAppContext, actions, div, prelude::*,
};
use ui_kit_gpui::text_field::{LINE_HEIGHT, MULTILINE_PAD_Y, TextField, TextFieldEvent};
use ui_kit_gpui::theme::space;

actions!(text_field_multiline_test, [Commit]);

const CHROME: f32 = 2.0 * MULTILINE_PAD_Y + 2.0;
const SELECT_ALL: &str = if cfg!(target_os = "macos") {
    "cmd-a"
} else {
    "ctrl-a"
};
const PASTE: &str = if cfg!(target_os = "macos") {
    "cmd-v"
} else {
    "ctrl-v"
};

struct Probe {
    field: Entity<TextField>,
    commits: Rc<Cell<usize>>,
    submits: Rc<RefCell<usize>>,
}

fn open(
    cx: &mut TestAppContext,
    width: f32,
    make: impl FnOnce(TextField) -> TextField + 'static,
) -> (Ui<'_>, Probe) {
    let field = cx.new(|cx| make(TextField::new(cx)));
    let submits = Rc::new(RefCell::new(0));
    let seen = submits.clone();
    cx.update(|cx| {
        cx.bind_keys([KeyBinding::new("ctrl-enter", Commit, Some("Host"))]);
        cx.subscribe(&field, move |_, e: &TextFieldEvent, _| {
            if *e == TextFieldEvent::Submit {
                *seen.borrow_mut() += 1;
            }
        })
        .detach();
    });
    let commits = Rc::new(Cell::new(0));
    let (f, c) = (field.clone(), commits.clone());
    let ui = launch(cx, width + 64.0, 400.0, move |_, _| {
        let c = c.clone();
        div()
            .key_context("Host")
            .on_action(move |_: &Commit, _, _| c.set(c.get() + 1))
            .p_8()
            .child(
                div()
                    .w(gpui::px(width))
                    .debug_selector(|| "field".into())
                    .child(f.clone()),
            )
            .into_any_element()
    });
    (
        ui,
        Probe {
            field,
            commits,
            submits,
        },
    )
}

fn text(ui: &mut Ui, p: &Probe) -> String {
    ui.cx.update(|_, cx| p.field.read(cx).text().to_owned())
}

fn height(ui: &mut Ui) -> f32 {
    f32::from(ui.must("field").size.height)
}

fn set(ui: &mut Ui, p: &Probe, value: &str) {
    let field = p.field.clone();
    let value = value.to_owned();
    ui.cx
        .update(|_, cx| field.update(cx, |f, cx| f.set_text(value, cx)));
    ui.frame();
}

#[gpui::test]
fn enter_inserts_a_newline_and_ctrl_enter_bubbles(cx: &mut TestAppContext) {
    // TEST_POINT: in a multi-line field Enter edits the text instead of submitting, while Ctrl+Enter
    // must reach the app's own binding so a commit box can submit from inside the field.
    let (mut ui, p) = open(cx, 300.0, |f| f.multiline(2, 6));
    ui.click("field");
    ui.cx.simulate_input("one");
    ui.press("enter");
    ui.cx.simulate_input("two");
    ui.cx.run_until_parked();
    assert_eq!(text(&mut ui, &p), "one\ntwo");
    assert_eq!(
        *p.submits.borrow(),
        0,
        "Enter must not submit a multi-line field"
    );
    ui.press("ctrl-enter");
    assert_eq!(
        p.commits.get(),
        1,
        "Ctrl+Enter did not reach the host binding"
    );
    assert_eq!(text(&mut ui, &p), "one\ntwo", "Ctrl+Enter edited the field");
}

#[gpui::test]
fn up_and_down_move_between_lines_and_home_end_stay_on_the_line(cx: &mut TestAppContext) {
    // TEST_POINT: vertical caret movement keeps the column across lines; Home and End act on the
    // caret's own line, not the whole text.
    let (mut ui, p) = open(cx, 300.0, |f| f.multiline(2, 6).with_text("abc\ndef\nghi"));
    ui.click("field");
    ui.press(&format!("{SELECT_ALL} right up"));
    ui.cx.simulate_input("1");
    ui.press("up");
    ui.cx.simulate_input("2");
    ui.press("down down");
    ui.cx.simulate_input("3");
    ui.cx.run_until_parked();
    assert_eq!(text(&mut ui, &p), "abc2\ndef1\nghi3");
    ui.press("up home");
    ui.cx.simulate_input("<");
    ui.press("end");
    ui.cx.simulate_input(">");
    ui.cx.run_until_parked();
    assert_eq!(text(&mut ui, &p), "abc2\n<def1>\nghi3");
}

#[gpui::test]
fn long_lines_wrap_and_down_moves_within_the_wrapped_line(cx: &mut TestAppContext) {
    // TEST_POINT: a line longer than the field soft-wraps into more rows (the field grows) and Down
    // walks those visual rows without leaving the text line.
    let long = "word ".repeat(40);
    let (mut ui, p) = open(cx, 200.0, move |f| {
        f.multiline(1, 20).with_text(long.trim_end().to_owned())
    });
    let rows = (height(&mut ui) - CHROME) / LINE_HEIGHT;
    assert!(rows >= 2.0, "a long line did not wrap: {rows} rows");
    ui.click("field");
    ui.press(&format!("{SELECT_ALL} left down"));
    ui.cx.simulate_input("|");
    ui.cx.run_until_parked();
    let after = text(&mut ui, &p);
    let at = after.find('|').unwrap();
    assert!(
        at > 0 && at < after.len() - 1,
        "Down left the wrapped line: caret at {at}"
    );
}

#[gpui::test]
fn the_field_grows_to_max_lines_then_stops(cx: &mut TestAppContext) {
    // TEST_POINT: height follows the line count between min_lines and max_lines and is capped there,
    // so a long message scrolls inside the field instead of pushing the layout.
    let (mut ui, p) = open(cx, 300.0, |f| f.multiline(2, 4));
    let lines = |n: f32| n * LINE_HEIGHT + CHROME;
    assert_eq!(height(&mut ui), lines(2.0), "empty field");
    set(&mut ui, &p, "a\nb\nc");
    assert_eq!(height(&mut ui), lines(3.0), "three lines");
    set(&mut ui, &p, "a\nb\nc\nd\ne\nf\ng\nh");
    assert_eq!(
        height(&mut ui),
        lines(4.0),
        "eight lines must stay at max_lines"
    );
    let field = ui.must("field");
    let bottom_row = gpui::point(
        field.center().x,
        field.bottom() - gpui::px(CHROME / 2.0 + LINE_HEIGHT / 2.0),
    );
    ui.cx.simulate_click(bottom_row, gpui::Modifiers::none());
    ui.cx.simulate_input("!");
    ui.cx.run_until_parked();
    assert_eq!(
        text(&mut ui, &p),
        "a\nb\nc\nd\ne\nf\ng\nh!",
        "the caret's last line was not scrolled into view"
    );
    let paste = "x\r\ny";
    ui.cx
        .update(|_, cx| cx.write_to_clipboard(ClipboardItem::new_string(paste.into())));
    ui.click("field");
    ui.press(&format!("{SELECT_ALL} {PASTE}"));
    assert_eq!(text(&mut ui, &p), "x\ny", "paste must keep the newline");
}

#[gpui::test]
fn single_line_fields_keep_their_behaviour(cx: &mut TestAppContext) {
    // TEST_POINT: the multi-line mode is opt-in; a plain field still submits on Enter, keeps one
    // control-height row, flattens pasted newlines and sends Home to the start of the text.
    let (mut ui, p) = open(cx, 300.0, |f| f.with_text("one"));
    assert_eq!(height(&mut ui), space::CONTROL_HEIGHT);
    ui.click("field");
    ui.press("enter");
    assert_eq!(*p.submits.borrow(), 1, "Enter must submit");
    assert_eq!(text(&mut ui, &p), "one");
    ui.cx
        .update(|_, cx| cx.write_to_clipboard(ClipboardItem::new_string("a\nb".into())));
    ui.press(&format!("end {PASTE} home"));
    ui.cx.simulate_input("^");
    ui.cx.run_until_parked();
    assert_eq!(text(&mut ui, &p), "^onea b");
    ui.press("ctrl-enter");
    assert_eq!(
        p.commits.get(),
        1,
        "Ctrl+Enter bubbles from a single-line field too"
    );
}
