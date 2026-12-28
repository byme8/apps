use serde_json::json;

use super::Room;
use crate::harness::NotReady;
use crate::link::standing::{Ask, Phase};

impl Room {
    fn status(&self) -> Option<String> {
        self.talk.standing().status
    }

    fn activity(&self) -> Option<String> {
        self.talk.standing().activity
    }
}

#[test]
fn the_activity_says_what_the_agent_does_and_the_status_what_it_waits_for() {
    let mut room = Room::working();
    assert_eq!(room.activity().as_deref(), Some("Fake agent is working"));
    assert_eq!(room.status(), None);
    room.is_asked_to_allow(1, "a");
    let waits = "Fake agent is waiting for your permission";
    assert_eq!(room.status().as_deref(), Some(waits));
    assert_eq!(room.activity(), None);
    room.talk.answer(1, "yes");
    room.hears("turnEnded", json!({ "reason": "endTurn" }));
    assert_eq!((room.status(), room.activity()), (None, None));
}

#[test]
fn before_the_start_there_is_no_status_and_after_a_failure_there_is_retry() {
    let mut room = Room::new();
    assert_eq!(room.status(), None);
    assert!(room.talk.thread.opening());
    assert_eq!(room.activity().as_deref(), Some("Starting the agent"));
    assert_eq!(room.status(), None);
    room.talk.not_ready(NotReady::CliMissing);
    assert_eq!(room.status().as_deref(), Some("Press Retry to go on."));
    assert_eq!(room.activity(), None);
    let standing = room.talk.standing();
    assert_eq!(standing.phase, Phase::Stopped);
    assert!(standing.trouble.is_some());
}

#[test]
fn requests_stand_in_the_order_of_their_numbers_with_their_calls() {
    let mut room = Room::working();
    room.is_asked_to_allow(5, "b");
    room.is_asked_to_allow(3, "a");
    let requests = room.talk.standing().requests;
    let shown: Vec<_> = requests
        .iter()
        .map(|request| (request.id, request.entry, request.title.as_str()))
        .collect();
    let (a, b) = (Some(room.key("a")), Some(room.key("b")));
    assert_eq!(shown, [(3, a, "a"), (5, b, "b")]);
    let Ask::Permission { question, choices } = &requests[0].ask else {
        panic!("a permission");
    };
    assert_eq!(question, "Allow this?");
    assert_eq!((choices[0].name.as_str(), choices[0].allows), ("Yes", true));
}
