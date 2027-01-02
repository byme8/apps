use serde_json::{Value, json};

use super::{Led, led, text_of, under};
use crate::link::intent::Intent;
use crate::server::command::Command;

fn said_to_agents(led: &Led) -> usize {
    let heard = led.app.hand.heard.iter();
    let is_answer = |command: &&Command| matches!(command, Command::Called { .. });
    heard.filter(|command| !is_answer(command)).count()
}

fn as_it_is(led: &Led) -> (String, usize) {
    let saved = led.app.room.desk.store.saved();
    let kept = format!("{:?} {:?}", saved.threads, saved.groups);
    (kept, said_to_agents(led))
}

fn is_refused(led: &mut Led, caller: u64, what: &Value, why: &str) {
    let before = as_it_is(led);
    let answer = led.app.call_by(caller, what);
    assert_eq!(answer["failed"], json!(true), "{what}: {answer}");
    assert!(text_of(&answer).contains(why), "{what}: {answer}");
    assert!(as_it_is(led) == before, "{what} changed something");
}

#[test]
fn a_wrong_call_changes_nothing_and_says_why() {
    // TEST_POINT: R4
    let mut led = led(1, |_| {});
    let (main, folder) = (led.main, led.project());
    let wrong = [
        (
            json!({ "prompt": " ", "folder": folder }),
            "prompt is empty",
        ),
        (json!({}), "needs a folder"),
        (json!({ "folder": "/nowhere" }), "/nowhere is not a folder"),
        (
            json!({ "folder": folder, "agent": "nobody" }),
            "no agent “nobody”",
        ),
        (
            json!({ "folder": folder, "model": "huge" }),
            "no model “huge”",
        ),
        (json!({ "thread": 99 }), "no thread 99"),
        (json!({ "thread": main }), "nothing was sent"),
        (
            json!({ "thread": 1, "title": "New", "model": "large" }),
            "takes title, model",
        ),
    ];
    for (more, why) in wrong {
        let mut what = json!({ "kind": "giveTask", "prompt": "Look.", "how": "do" });
        for (name, value) in more.as_object().expect("fields") {
            what[name] = value.clone();
        }
        is_refused(&mut led, main, &what, why);
    }
    let what = json!({ "kind": "createThread", "prompt": "Look.", "folder": folder });
    is_refused(&mut led, main, &what, "give_task");
}

#[test]
fn a_wrong_after_changes_nothing_and_says_why() {
    // TEST_POINT: R4, R20
    let mut led = led(1, |_| {});
    let (main, folder) = (led.main, led.project());
    let (exporter, icons) = (led.finished("Exporter"), led.finished("Icons"));
    led.app.does(Intent::Settle { thread: icons });
    let new = |after: u64| json!({ "folder": folder, "after": [exporter, after] });
    let wrong = [
        (new(99), "no thread 99 to wait for"),
        (new(main), "is not a task"),
        (new(1), "is not a task"),
        (new(icons), "is settled"),
        (json!({ "thread": 1, "after": [exporter] }), "takes after"),
    ];
    for (more, why) in wrong {
        let mut what = json!({ "kind": "giveTask", "prompt": "Look.", "how": "do" });
        for (name, value) in more.as_object().expect("fields") {
            what[name] = value.clone();
        }
        is_refused(&mut led, main, &what, why);
    }
}

#[test]
fn another_thread_neither_gives_nor_wakes_nor_moves_the_main_thread() {
    // TEST_POINT: R4 and R10, with the mode off too
    let mut led = led(1, |_| {});
    led.writes(1, "go");
    let main = led.main;
    let folder = led.project();
    let calls = [
        (
            json!({ "kind": "giveTask", "prompt": "Look.", "how": "do", "folder": folder }),
            "Only the main thread",
        ),
        (
            json!({ "kind": "sendMessage", "thread": main, "text": "Done." }),
            "report",
        ),
        (
            json!({ "kind": "stopThread", "thread": main }),
            "nothing was stopped",
        ),
        (
            json!({ "kind": "settleThread", "thread": main }),
            "nothing was settled",
        ),
        (
            json!({ "kind": "organiseThreads", "threads": [main], "place": { "top": true } }),
            "nothing was moved",
        ),
        (
            json!({ "kind": "report", "label": "check", "line": "Done" }),
            "no task",
        ),
    ];
    for is_on in [true, false] {
        led.app.room.at_board(super::BoardAct::Switch { is_on });
        led.app.settle();
        for (what, why) in &calls {
            is_refused(&mut led, 1, what, why);
        }
    }
}

#[test]
fn only_the_main_agent_settles_a_task() {
    // TEST_POINT: R19, also through a thread above it
    let mut led = led(3, |saved| under(saved, 1, 2));
    led.gives_to(2);
    led.reports(2, "check", "Done");
    led.ends(2);
    led.writes(1, "go");
    led.writes(3, "go");
    let why = "nothing was settled";
    let task = json!({ "kind": "settleThread", "thread": 2 });
    is_refused(&mut led, 3, &task, why);
    is_refused(&mut led, 1, &task, why);
    let tree = json!({ "kind": "settleThread", "below": true });
    is_refused(&mut led, 1, &tree, why);
    led.writes(2, "go");
    is_refused(&mut led, 2, &json!({ "kind": "settleThread" }), why);
    led.ends(2);

    let settled = led.app.call_by(led.main, &task);
    assert_eq!(settled["failed"], json!(false), "{settled}");
    assert!(led.record(2).aside);
}
