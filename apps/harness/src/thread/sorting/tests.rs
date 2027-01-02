use serde_json::{Value, json};

use super::check::{Place, check};
use super::pieces::shortened;

fn answer(change: &[(&str, Value)]) -> Value {
    let mut answer = json!({
        "saysNext": true, "place": "ready", "line": "The list",
        "progress": "", "isRisky": false,
    });
    for (field, value) in change {
        answer[*field] = value.clone();
    }
    answer
}

#[test]
fn an_answer_in_another_form_is_an_error() {
    // TEST_POINT: stage step 9 and R19, no model marks as done
    assert!(check(answer(&[])).is_some());
    for (field, value) in [
        ("place", json!("done")),
        ("line", json!(null)),
        ("isRisky", json!("no")),
        ("thread", json!(4)),
    ] {
        assert!(check(answer(&[(field, value)])).is_none(), "{field}");
    }
    assert_eq!(check(answer(&[("saysNext", json!(false))])), Some(None));
}

#[test]
fn the_line_and_the_progress_are_cut() {
    let long = json!("word\n".repeat(60));
    let sorted = check(answer(&[("line", long.clone()), ("progress", long)]));
    let sorted = sorted.flatten().expect("a place");
    assert_eq!(sorted.place, Place::Ready);
    assert!(sorted.line.chars().count() <= 120 && sorted.line.ends_with('…'));
    assert!(sorted.progress.chars().count() <= 40 && !sorted.progress.contains('\n'));
}

#[test]
fn a_long_entry_keeps_its_start_and_its_end() {
    // TEST_POINT: stage step 7
    let text = format!("start{}Shall I go on?", "é".repeat(20_000));
    let short = shortened(&text);
    assert!(short.starts_with("start") && short.ends_with("Shall I go on?"));
    assert!(short.chars().count() < 6_100);
    assert_eq!(shortened("short"), "short");
}
