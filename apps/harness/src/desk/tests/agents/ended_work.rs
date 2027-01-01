use serde_json::{Value, json};

use crate::desk::tests::hand::{App, launch};
use crate::desk::tests::support::ended;
use crate::link::threads::Mark;

fn run(state: &str) -> Value {
    let task = json!({
        "id": "run-1", "kind": "worker", "name": "Build", "state": state, "started": 1,
    });
    json!({ "event": "tasks", "data": { "list": [task] } })
}

fn rests_after_a_run() -> App {
    let mut app = launch(1, &[1], |_| {});
    app.starts_turn("go");
    app.update(1, run("working"));
    app.update(1, ended());
    app.update(1, run("done"));
    app
}

fn last(app: &App, field: &str) -> String {
    let told = app.told("prompt", field).pop().expect("a prompt");
    told.as_str().unwrap_or_default().to_string()
}

#[test]
fn a_run_that_brings_its_report_starts_a_turn_and_is_not_told_again() {
    let mut app = rests_after_a_run();

    let what =
        json!({ "kind": "runEnded", "run": "run-1", "name": "Build", "report": "All built." });
    let answer = app.call(&what);

    assert_eq!(answer["failed"], json!(false), "{answer}");
    assert_eq!(app.mark(1), Mark::Working);
    let text = last(&app, "text");
    assert!(text.starts_with("<worker_report>\n"), "{text}");
    assert!(
        text.contains("Build") && text.contains("All built."),
        "{text}"
    );
    assert!(!last(&app, "context").contains("run-1"));
    app.update(1, ended());
    app.sends("and now?");
    assert!(!last(&app, "context").contains("run-1"));
}

#[test]
fn work_without_a_run_wakes_the_agent_and_leaves_the_promised_report_open() {
    let mut app = rests_after_a_run();

    let what = json!({ "kind": "runEnded", "name": "sleep 5", "report": "The command ended." });
    let answer = app.call(&what);

    assert_eq!(answer["failed"], json!(false), "{answer}");
    assert_eq!(app.mark(1), Mark::Working);
    let text = last(&app, "text");
    assert!(text.starts_with("<background_work>\n"), "{text}");
    assert!(text.contains("The command ended."), "{text}");
    let context = last(&app, "context");
    assert!(
        context.contains("<worker_runs>") && context.contains("run-1"),
        "{context}"
    );
}

#[test]
fn work_that_ends_during_a_turn_is_given_to_that_turn() {
    let mut app = launch(1, &[1], |_| {});
    app.starts_turn("go");

    app.call(&json!({ "kind": "runEnded", "name": "sleep 5", "report": "The command ended." }));

    let steered = app.told("steer", "text");
    assert_eq!(steered.len(), 1);
    let text = steered[0].as_str().expect("a text");
    assert!(text.starts_with("<background_work>\n"), "{text}");
    assert_eq!(app.told("prompt", "text").len(), 1);
}
