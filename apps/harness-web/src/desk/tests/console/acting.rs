use serde_json::{Value, json};

use super::{AtConsole, FAST};
use crate::link::beside::console::{ConsoleAct, Ending};
use crate::server::manual::ManualEvent;
use crate::thread::ThreadId;

fn at_turn() -> AtConsole {
    AtConsole::live(&json!({
        "inTurn": true,
        "tools": [{ "id": "t1", "title": "Search", "output": "found" }],
        "requests": [{ "id": "r1", "title": "Edit", "asked": "Edit it?" }],
    }))
}

#[test]
fn a_reply_is_said_and_an_empty_one_is_not() {
    let mut at = at_turn();
    at.says(" \n");
    assert!(at.acts().is_empty());
    at.says("The heights are kept **too long**.");
    let text = "The heights are kept **too long**.";
    assert_eq!(at.act(), json!({ "do": "say", "text": text }));
}

#[test]
fn a_running_tool_is_finished_and_a_request_taken_back() {
    let mut at = at_turn();
    let state = at.shows();
    assert_eq!(state.tools[0].output, "found");
    assert_eq!(state.requests[0].asked, "Edit it?");
    for (has_failed, outcome) in [(false, "completed"), (true, "failed")] {
        at.does(ConsoleAct::Finish {
            thread: 1,
            tool: "t1".to_string(),
            has_failed,
            output: "two".to_string(),
            speed: FAST,
        });
        let done = json!({ "do": "toolDone", "id": "t1", "outcome": outcome, "output": "two" });
        assert_eq!(at.act(), done);
    }
    at.does(ConsoleAct::TakeBack {
        thread: 1,
        request: "r1".to_string(),
        speed: FAST,
    });
    assert_eq!(at.act(), json!({ "do": "withdraw", "id": "r1" }));
}

#[test]
fn every_way_to_end_is_its_act() {
    let ends = |reason: &str| json!({ "do": "end", "reason": reason });
    let fails = |act: &Value| {
        (
            act["failure"]["kind"].clone(),
            act["failure"]["sessionEnded"].clone(),
        )
    };
    let mut at = at_turn();
    for (how, reason) in [
        (Ending::EndTurn, "endTurn"),
        (Ending::TokenLimit, "maxTokens"),
        (Ending::TooManyTurns, "maxTurnRequests"),
        (Ending::Refusal, "refusal"),
    ] {
        at.ends(how);
        assert_eq!(at.act(), ends(reason));
    }
    for (how, kind, session_ended) in [
        (Ending::SignIn, "signIn", false),
        (Ending::AgentError, "agent", false),
        (Ending::Crash, "agent", true),
    ] {
        at.ends(how);
        assert_eq!(fails(&at.act()), (json!(kind), json!(session_ended)));
    }
    at.ends(Ending::ServerExit);
    assert_eq!(at.act(), json!({ "do": "exit" }));
}

#[test]
fn between_turns_only_the_session_can_be_ended() {
    let mut at = AtConsole::live(&json!({}));
    at.ends(Ending::EndTurn);
    at.ends(Ending::SignIn);
    assert!(at.acts().is_empty());
    at.ends(Ending::Crash);
    assert_eq!(at.acts().len(), 1);
}

#[test]
fn a_refusal_stands_until_the_next_act() {
    let mut at = at_turn();
    let refused = |problem: &str| ManualEvent::Refused {
        thread: ThreadId(1),
        problem: problem.to_string(),
    };
    at.tells(refused("The page is too large."));
    assert_eq!(
        at.shows().refused.as_deref(),
        Some("The page is too large.")
    );
    at.says("On.");
    assert_eq!(at.shows().refused, None);
    at.tells(refused("No."));
    at.hears(None, &json!({ "inTurn": true }));
    assert_eq!(at.shows().refused, None);
}
