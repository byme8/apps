use serde_json::{Value, json};

use super::{AtConsole, filled};
use crate::link::beside::console::{ConsoleState, Ending, Filled, Kind};
use crate::server::manual::Finish;

const REPLY: &str = "The heights are kept **too long**.";
const QUESTION: &str = "Why does the list jump?";
const YOUR_TURN: &str = "Your turn: you are the agent.";

fn asked_by_harness(changes: &Value) -> AtConsole {
    let mut at = AtConsole::new(1, Some(1));
    at.room.starts_turn(QUESTION);
    at.room.to_agents();
    let message = json!({ "kind": "message", "text": QUESTION, "images": 0 });
    at.hears(Some(message), changes);
    at
}

fn line_and_next(state: &ConsoleState) -> (&str, &str) {
    (&state.line, &state.next)
}

#[test]
fn no_thread_and_two_threads() {
    let mut at = AtConsole::new(0, None);
    assert_eq!(at.shows().line, "Open a thread to play its agent.");
    let mut at = AtConsole::new(2, Some(2));
    let state = at.shows();
    let line = state.thread_line.clone().expect("a line");
    assert!(line.starts_with("Thread: ") && line.ends_with(" \u{b7} Fake agent"));
    let closed = ("No session is running.", "Playing starts one.");
    assert_eq!(line_and_next(state), closed);
}

#[test]
fn gone_and_start() {
    let mut at = AtConsole::new(1, Some(1));
    at.says(REPLY);
    at.room.opens(1);
    at.hears(None, &json!({}));
    assert_eq!(at.act()["do"], "say");
    let state = at.shows();
    let start = "Send a message in Harness, or play a scenario.";
    assert_eq!(line_and_next(state), (start, ""));
    let hint = "No message is waiting: what you do shows up as background work";
    assert_eq!(state.hint, hint);
}

#[test]
fn message_and_turn() {
    let mut at = asked_by_harness(&json!({ "inTurn": true }));
    let next = "Use the buttons, or reply below. End turn hands over to Harness.";
    assert_eq!(line_and_next(at.shows()), (YOUR_TURN, next));
    let log = at.log();
    let last = log.last().expect("a message");
    assert_eq!(
        (last.line.as_str(), last.text.as_str()),
        ("Message", QUESTION)
    );

    at.says(REPLY);
    let search = Filled {
        finish: Finish::Later,
        ..filled(Kind::Search, &["measureRows", "src/list.ts:3"])
    };
    assert_eq!(at.uses(search), None);
    let acts = at.acts();
    assert_eq!(
        (&acts[0]["do"], &acts[1]["finish"]),
        (&json!("say"), &json!("later"))
    );
    let tools = json!([{ "id": "t1", "title": "Search", "output": "src/list.ts:3" }]);
    at.hears(
        None,
        &json!({ "inTurn": true, "tools": tools, "canSave": true }),
    );
    let state = at.shows();
    assert_eq!((state.tools.len(), state.line.as_str()), (1, YOUR_TURN));
}

#[test]
fn asked() {
    let ask = |id: &str| json!({ "id": id, "title": "Edit", "asked": "Edit src/list.ts?" });
    let mut at = asked_by_harness(&json!({ "inTurn": true, "requests": [ask("r1")] }));
    let next = "Answer in Harness, or press Take back under Running.";
    let line = "Harness was asked: Edit src/list.ts?";
    assert_eq!(line_and_next(at.shows()), (line, next));

    let both = json!({ "inTurn": true, "requests": [ask("r1"), ask("r2")] });
    at.hears(None, &both);
    let more = "Harness was asked: Edit src/list.ts? And 1 more.";
    assert_eq!(at.shows().line, more);

    let answer = json!({ "kind": "answer", "asked": "Edit src/list.ts?", "choice": "Allow" });
    at.hears(Some(answer), &json!({ "inTurn": true }));
    let answered = "Edit src/list.ts? Answered \u{201C}Allow\u{201D}.";
    assert_eq!(at.shows().answer.as_deref(), Some(answered));
    at.says(REPLY);
    assert_eq!(at.shows().answer, None);
}

#[test]
fn ended_and_crashed() {
    let mut at = asked_by_harness(&json!({ "inTurn": true }));
    at.ends(Ending::EndTurn);
    at.room.hears(1, crate::desk::tests::support::ended());
    let ended = json!({ "kind": "ended", "how": "endTurn" });
    at.hears(Some(ended), &json!({ "canSave": true }));
    let start = "Send a message in Harness, or play a scenario.";
    assert_eq!(line_and_next(at.shows()), ("Turn ended.", start));

    let mut at = asked_by_harness(&json!({ "inTurn": true }));
    at.ends(Ending::Crash);
    let crashed = json!({ "kind": "ended", "how": "crashed" });
    at.hears(Some(crashed), &json!({ "living": false }));
    let line = "The session has crashed. Press Retry in Harness.";
    assert_eq!(line_and_next(at.shows()), (line, ""));
}

#[test]
fn playing() {
    let requests = json!([{ "id": "r1", "title": "Edit", "asked": "Edit it?" }]);
    let state = json!({ "inTurn": true, "scenario": "edit", "requests": requests });
    let mut at = asked_by_harness(&state);
    let asked = ("Playing edit\u{2026}", "Harness was asked: Edit it?");
    assert_eq!(line_and_next(at.shows()), asked);
}

#[test]
fn questions_and_plans_have_no_fields_beside_their_own() {
    let at = AtConsole::new(1, Some(1));
    let kinds = &at.room.desk.console_shown().kinds;
    let empty = kinds.iter().filter(|form| form.fields.is_empty());
    let empty: Vec<Kind> = empty.map(|form| form.kind).collect();
    assert_eq!(empty, [Kind::Question, Kind::Plan]);
}
