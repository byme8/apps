use serde_json::{Value, json};

use super::{Summary, folds, of};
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

fn places(transcript: &Transcript, is_asked: impl Fn(&str) -> bool) -> Vec<[u64; 2]> {
    let runs = of(transcript.entries(), |entry| folds(entry, false, &is_asked));
    runs.map(|run| [run.first, run.last]).collect()
}

fn line(updates: Vec<Value>) -> String {
    Summary::of(told(updates).entries()).text
}

#[test]
fn finished_calls_side_by_side_form_a_run() {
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
    assert_eq!(places(&told(updates), |_| false), [[1, 2], [6, 8]]);
}

#[test]
fn a_call_that_did_not_finish_well_is_never_folded() {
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
        let runs = places(&told(updates), |_| false);
        assert_eq!(runs, [[1, 2], [4, 5]], "{status}");
    }
}

#[test]
fn a_call_at_work_is_in_the_run_only_while_the_turn_goes_on() {
    let told = told(vec![done("a"), tool("b", "execute", "inProgress", &[])]);
    let runs = |is_working| of(told.entries(), move |one| folds(one, is_working, |_| false));
    assert_eq!(runs(true).count(), 1);
    assert_eq!(runs(false).count(), 0);
}

#[test]
fn a_call_waiting_for_permission_is_never_folded() {
    let told = told(["a", "b", "c", "d", "e"].map(done).to_vec());
    assert_eq!(places(&told, |id| id == "c"), [[1, 2], [4, 5]]);
}

#[test]
fn a_line_counts_each_kind_of_work_in_the_order_it_came() {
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
    assert_eq!(line(vec![done("a"), done("b")]), "Ran 2 commands");
}
