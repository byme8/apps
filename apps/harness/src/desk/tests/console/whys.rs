use serde_json::{Value, json};

use super::{AtConsole, filled};
use crate::link::beside::console::{ConsoleState, Kind};
use crate::server::event::{Event, Failure};

const UNSAVED: &str = "Nothing was done by hand since the last message";

fn whys(state: &ConsoleState) -> [Option<&str>; 4] {
    let why = &state.why;
    [&why.act, &why.play, &why.end, &why.take_back].map(Option::as_deref)
}

fn ends_with(at: &mut AtConsole, session_ended: bool, state: &Value) {
    let failure = json!({
        "kind": "agent", "message": "Ended", "detail": "", "sessionEnded": session_ended,
    });
    let how = if session_ended { "crashed" } else { "failed" };
    at.room
        .hears(1, json!({ "event": "failed", "data": failure }));
    at.hears(Some(json!({ "kind": "ended", "how": how })), state);
}

#[test]
fn without_a_thread_everything_waits_for_one() {
    let mut at = AtConsole::new(1, None);
    let state = at.shows();
    let why = Some("Open a thread in Harness first");
    assert_eq!(whys(state), [why; 4]);
    assert_eq!((state.thread, state.thread_line.as_deref()), (None, None));
    assert_eq!(state.line, "Open a thread to play its agent.");
    assert_eq!(state.hint, "Open a thread in Harness first.");
}

#[test]
fn a_closed_thread_can_be_played_and_an_opening_one_cannot() {
    let mut at = AtConsole::new(1, Some(1));
    let idle = Some("Send a message in Harness first");
    assert_eq!(whys(at.shows()), [None, None, idle, None]);
    at.plays("reply");
    let opening = Some("Harness is still opening the thread");
    assert_eq!(whys(at.shows()), [opening; 4]);
    let problem = at.uses(filled(Kind::Think, &["Wait"]));
    assert_eq!(
        problem.as_deref(),
        Some("Harness is still opening the thread.")
    );
}

#[test]
fn a_server_that_starts_comes_before_the_thread() {
    let mut at = AtConsole::new(1, Some(1));
    at.room.desk.server = crate::server::ServerState::Starting;
    assert_eq!(whys(at.shows()), [Some("Harness is still starting"); 4]);
    assert_eq!(at.shows().line, "Harness is starting.");
}

#[test]
fn a_turn_can_be_ended_and_saved_when_something_was_done() {
    let mut at = AtConsole::live(&json!({ "inTurn": true }));
    let state = at.shows();
    assert_eq!(whys(state), [None; 4]);
    assert_eq!(state.why.save.as_deref(), Some(UNSAVED));
    assert_eq!(state.line, "Your turn: you are the agent.");
    assert_eq!(
        state.hint,
        "Enter streams the reply, Shift+Enter starts a new line"
    );
    at.hears(None, &json!({ "inTurn": true, "canSave": true }));
    assert_eq!(at.shows().why.save, None);
}

#[test]
fn a_scenario_that_plays_blocks_all_but_taking_back() {
    let playing = json!({ "inTurn": true, "scenario": "edit" });
    let mut at = AtConsole::live(&playing);
    let why = Some("A scenario is playing. Press Stop playing first");
    let state = at.shows();
    assert_eq!(whys(state), [why, why, why, None]);
    assert_eq!((state.is_playing, state.is_paused), (true, false));
    assert_eq!(state.line, "Playing edit\u{2026}");
    at.says("On.");
    at.plays("reply");
    assert!(at.room.to_agents().is_empty());

    at.hears(
        None,
        &json!({ "inTurn": true, "scenario": "edit", "paused": true }),
    );
    let state = at.shows();
    assert!(state.is_paused);
    assert_eq!(state.line, "Paused in edit.");
    let next = "Press Next step, Continue or Take over under Scenarios.";
    assert_eq!(state.next, next);
}

#[test]
fn after_an_error_of_the_agent_a_scenario_waits_for_retry() {
    let mut at = AtConsole::live(&json!({ "inTurn": true }));
    ends_with(&mut at, false, &json!({}));
    let state = at.shows();
    let idle = Some("Send a message in Harness first");
    let retry = Some("Press Retry in Harness first");
    assert_eq!(whys(state), [None, retry, idle, None]);
    assert_eq!(state.line, "Turn ended: agent error.");
    assert_eq!(state.next, "Press Retry in Harness to go on.");

    at.room
        .does(crate::link::intent::Intent::Retry { thread: 1 });
    let state = at.shows();
    assert_eq!(whys(state), [None, None, idle, None]);
    assert_eq!(state.next, "Send a message in Harness, or play a scenario.");
}

#[test]
fn after_a_crash_all_waits_for_retry() {
    let mut at = AtConsole::live(&json!({ "inTurn": true }));
    ends_with(&mut at, true, &json!({ "living": false }));
    let state = at.shows();
    let crashed = Some("The session has crashed. Press Retry in Harness");
    assert_eq!(whys(state), [crashed; 4]);
    assert_eq!(
        state.line,
        "The session has crashed. Press Retry in Harness."
    );
}

#[test]
fn a_lost_server_is_named() {
    let mut at = AtConsole::live(&json!({ "inTurn": true }));
    let reason = Failure {
        message: "Ended".to_string(),
        stderr: String::new(),
    };
    at.room.desk.route(Event::Closed { reason });
    let lost = Some("The server has exited. Press Retry in Harness");
    assert_eq!(whys(at.shows()), [lost; 4]);
}
