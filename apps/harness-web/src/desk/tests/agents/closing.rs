use serde_json::json;

use super::while_it_runs::{answered, slow_start, text, working};

const EACH: [(&str, &str); 11] = [
    (
        r#"{ "kind": "createThread", "prompt": "a" }"#,
        "Harness is closing, so no thread was started.",
    ),
    (
        r#"{ "kind": "listAgents" }"#,
        "Harness is closing, so nothing was read.",
    ),
    (
        r#"{ "kind": "stopThread", "thread": 2 }"#,
        "Harness is closing, so nothing was stopped.",
    ),
    (
        r#"{ "kind": "settleThread" }"#,
        "Harness is closing, so nothing was settled.",
    ),
    (
        r#"{ "kind": "listThreads" }"#,
        "Harness is closing, so nothing was read.",
    ),
    (
        r#"{ "kind": "readThread", "thread": 2 }"#,
        "Harness is closing, so nothing was read.",
    ),
    (
        r#"{ "kind": "sendMessage", "thread": 2, "text": "a" }"#,
        "Harness is closing, so nothing was sent.",
    ),
    (
        r#"{ "kind": "organiseThreads", "threads": [2], "place": { "top": true } }"#,
        "Harness is closing, so nothing was moved.",
    ),
    (
        r#"{ "kind": "createGroup", "name": "a" }"#,
        "Harness is closing, so no group was made.",
    ),
    (
        r#"{ "kind": "editGroup", "group": "Release" }"#,
        "Harness is closing, so nothing was read.",
    ),
    (
        r#"{ "kind": "editGroup", "group": "Release", "name": "b" }"#,
        "Harness is closing, so nothing was changed.",
    ),
];

#[test]
fn every_tool_says_in_its_own_words_that_harness_is_closing() {
    let mut app = working();
    let slow = app.calls(1, &slow_start(&json!({})));
    app.room.desk.leave(flume::bounded(1).0);
    let before = app.room.desk.store.saved().clone();
    let calls: Vec<u64> = EACH
        .iter()
        .map(|(what, _)| app.calls(1, &serde_json::from_str(what).expect("a call")))
        .collect();
    let told = answered(&mut app, slow);
    assert_eq!(text(&told), EACH[0].1);
    for (call, (what, words)) in calls.into_iter().zip(EACH) {
        let told = app.answer_to(call).expect(what);
        assert_eq!((text(&told), &told["failed"]), (words, &json!(true)));
    }
    assert_eq!(app.room.desk.store.saved().threads, before.threads);
}
