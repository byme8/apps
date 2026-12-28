use serde_json::json;

use crate::desk::talk::Told;
use crate::desk::tests::Room;
use crate::desk::tests::support::{asks_permission, ended};
use crate::link::intent::{Decision, Intent};
use crate::link::threads::Mark;
use crate::server::event::{Event, Failure};
use crate::server::manual::Speed;
use crate::thread::ThreadId;

fn at_rest() -> Room {
    let mut room = Room::with(2, Some(1));
    room.starts_turn("go");
    room.hears(1, ended());
    room.goes_to(2);
    room.does(Intent::Settle { thread: 1 });
    assert_eq!(room.settled(), [1]);
    room
}

fn is_back(room: &mut Room) -> bool {
    room.settled().is_empty() && room.threads().contains(&1)
}

#[test]
fn a_message_of_the_user_brings_a_settled_thread_back() {
    let mut room = at_rest();
    room.goes_to(1);
    assert_eq!(room.settled(), [1]);
    room.starts_turn("once more");
    assert!(is_back(&mut room));
}

#[test]
fn a_message_that_is_queued_or_steered_or_comes_from_an_agent_brings_it_back() {
    let mut room = at_rest();
    let talk = room.desk.talk_mut(ThreadId(1)).expect("the talk");
    talk.told.push(Told::Stirred);
    room.pump();
    assert!(is_back(&mut room));
}

#[test]
fn a_scenario_played_by_hand_brings_a_settled_thread_back() {
    let mut room = at_rest();
    room.desk.with_thread(ThreadId(1), |talk| {
        talk.play_by_hand("long".to_string(), Speed::Fast, None);
    });
    room.pump();
    assert!(is_back(&mut room));
}

#[test]
fn a_permission_and_a_question_bring_a_settled_thread_back() {
    let mut room = at_rest();
    room.hears(1, asks_permission(3));
    assert!(is_back(&mut room));

    let mut room = at_rest();
    let choice = json!({ "label": "one", "description": "" });
    let question =
        json!({ "header": "", "text": "Which?", "multiple": false, "choices": [choice] });
    let tool = json!({ "id": "ask", "title": "Asks" });
    let asked = json!({ "request": 4, "tool": tool, "questions": [question] });
    room.hears(1, json!({ "event": "question", "data": asked }));
    assert!(is_back(&mut room));
}

#[test]
fn an_agent_that_fails_brings_its_settled_thread_back() {
    let mut room = at_rest();
    let failed = json!({
        "kind": "agent", "message": "It broke.", "detail": "", "sessionEnded": true,
    });
    room.hears(1, json!({ "event": "failed", "data": failed }));
    assert_eq!(room.mark(1), Mark::Failed);
    assert!(is_back(&mut room));
}

#[test]
fn the_end_of_a_turn_a_look_and_a_lost_server_do_not_bring_it_back() {
    let mut room = Room::with(2, Some(1));
    room.starts_turn("go");
    room.desk
        .store
        .edit(ThreadId(1), |record| record.aside = true);
    room.hears(1, ended());
    assert_eq!(room.settled(), [1]);

    room.goes_to(2);
    room.goes_to(1);
    assert_eq!(room.settled(), [1]);
    let (message, stderr) = ("the server is gone".to_string(), String::new());
    let reason = Failure { message, stderr };
    room.desk.route(Event::Closed { reason });
    room.pump();
    assert_eq!(room.settled(), [1]);
}

#[test]
fn nothing_comes_back_while_harness_quits() {
    let mut room = at_rest();
    room.goes_to(2);
    room.starts_turn("still at work");
    room.does(Intent::Quit);
    room.decides(Decision::Confirm);
    room.hears(1, asks_permission(3));
    assert_eq!(room.settled(), [1]);
}

#[test]
fn a_settled_thread_stays_settled_over_a_restart() {
    let mut room = at_rest().restart();
    assert_eq!(room.settled(), [1]);
    assert_eq!(room.threads(), [2]);
}
