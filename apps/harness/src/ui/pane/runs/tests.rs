use serde_json::{Value, json};

use super::{Summary, of};
use crate::thread::transcript::Transcript;

fn tool(id: &str, kind: &str, status: &str, paths: &[&str]) -> Value {
    let data = json!({ "id": id, "title": id, "kind": kind, "status": status, "paths": paths });
    json!({ "event": "tool", "data": data })
}

fn done(id: &str) -> Value {
    tool(id, "execute", "completed", &[])
}

fn text() -> Value {
    json!({ "event": "text", "data": { "messageId": null, "text": "Next." } })
}

fn told(updates: Vec<Value>) -> Transcript {
    let mut transcript = Transcript::default();
    for update in updates {
        transcript.take(serde_json::from_value(update).expect("an update in the server's shape"));
    }
    transcript
}

fn line(updates: Vec<Value>) -> String {
    Summary::of(told(updates).entries()).text
}

#[test]
fn finished_calls_side_by_side_form_a_run() {
    // TEST_POINT: D28, a text between two calls ends the run, and one call alone stays a line of its own
    let updates = vec![
        done("a"),
        done("b"),
        text(),
        done("c"),
        text(),
        done("d"),
        done("e"),
        done("f"),
    ];
    assert_eq!(of(told(updates).entries(), |_| false), [0..2, 5..8]);
}

#[test]
fn a_call_that_did_not_finish_well_is_never_folded() {
    // TEST_POINT: D28, a failure, a refusal or work in progress must stay in sight between folded calls
    let statuses = [
        "failed",
        "declined",
        "rejected",
        "withdrawn",
        "pending",
        "inProgress",
    ];
    for status in statuses {
        let odd = tool("odd", "execute", status, &[]);
        let updates = vec![done("a"), done("b"), odd, done("c"), done("d")];
        let runs = of(told(updates).entries(), |_| false);
        assert_eq!(runs, [0..2, 3..5], "{status}");
    }
}

#[test]
fn a_call_waiting_for_permission_is_never_folded() {
    // TEST_POINT: D28, the call the user is asked about must be visible above the request
    let told = told(["a", "b", "c", "d", "e"].map(done).to_vec());
    assert_eq!(of(told.entries(), |id| id == "c"), [0..2, 3..5]);
}

#[test]
fn a_line_counts_each_kind_of_work_in_the_order_it_came() {
    // TEST_POINT: D28, the line is all the user sees of the folded work, so its counts must be right
    let updates = vec![
        tool("1", "read", "completed", &["a.rs"]),
        tool("2", "execute", "completed", &[]),
        tool("3", "read", "completed", &["b.rs"]),
        tool("4", "search", "completed", &[]),
        tool("5", "search", "completed", &[]),
        tool("6", "fetch", "completed", &[]),
        tool("7", "other", "completed", &[]),
    ];
    let expected = "Read 2 files, ran 1 command, searched 2 times, fetched 1 page and used 1 tool";
    assert_eq!(line(updates), expected);
}

#[test]
fn a_file_worked_on_twice_is_counted_once() {
    // TEST_POINT: "changed 3 files" for three edits of one file would mislead
    let updates = vec![
        tool("1", "edit", "completed", &["a.rs"]),
        tool("2", "edit", "completed", &["a.rs"]),
        tool("3", "delete", "completed", &["b.rs"]),
        tool("4", "move", "completed", &["c.rs", "d.rs"]),
    ];
    assert_eq!(line(updates), "Changed 3 files");
}

#[test]
fn a_run_of_one_kind_has_a_line_without_and() {
    // TEST_POINT: the most common run, only commands, reads as one plain sentence
    assert_eq!(line(vec![done("a"), done("b")]), "Ran 2 commands");
}
