use serde_json::{Value, json};

use super::sub_agent::{RUN, working};
use super::{agent, changes, step};
use crate::desk::tests::Room;
use crate::link::around::details::RunFoot;
use crate::link::change::{Asks, Change, Row};
use crate::link::intent::Intent;

fn permission(tool: &str) -> Value {
    json!({ "event": "permission", "data": {
        "request": 7,
        "tool": { "id": tool, "title": "Runs" },
        "choices": [{ "id": "yes", "name": "Allow", "allows": true }],
    } })
}

fn asks(row: &Row) -> Option<Asks> {
    match row {
        Row::Tool { asks, .. } => *asks,
        _ => panic!("a tool"),
    }
}

impl Room {
    fn foot(&mut self) -> Option<RunFoot> {
        self.around().foot
    }
}

#[test]
fn a_request_of_a_sub_agent_is_on_its_row_and_in_its_foot_until_it_is_answered() {
    let mut room = working();
    room.hears(
        1,
        step(RUN, "tool", json!({ "id": "run", "title": "Runs" })),
    );
    room.shows_run(Some(RUN));
    let batches = room.subscribes();
    let quiet = RunFoot {
        has_reported: true,
        asks: None,
        request: None,
    };
    assert_eq!(room.foot(), Some(quiet.clone()));
    changes(&batches);

    room.hears(1, permission("run"));
    let waiting = RunFoot {
        asks: Some(Asks::Permission),
        request: Some(7),
        ..quiet.clone()
    };
    assert_eq!(room.foot(), Some(waiting));
    assert_eq!(asks(&room.rows(Some(RUN))[1]), Some(Asks::Permission));
    assert!(room.body(Some(RUN), 2).is_some());
    let sent = |told: Vec<Change>| {
        let mut rows = told.into_iter().filter_map(|change| match change {
            Change::Entry { entry } if entry.key == 2 => Some(asks(&entry.row)),
            _ => None,
        });
        rows.next_back()
    };
    assert_eq!(sent(changes(&batches)), Some(Some(Asks::Permission)));

    room.does(Intent::Answer {
        thread: 1,
        request: 7,
        choice: "yes".to_string(),
    });
    assert_eq!(room.foot(), Some(quiet));
    assert_eq!(sent(changes(&batches)), Some(None));
    assert_eq!(room.body(Some(RUN), 2), None);
}

#[test]
fn a_request_of_the_thread_is_told_in_the_foot_of_a_sub_agent() {
    let mut room = working();
    room.shows_run(Some(RUN));
    room.hears(1, permission("own"));
    let foot = room.foot().expect("a foot");
    assert_eq!((foot.asks, foot.request), (None, Some(7)));
}

#[test]
fn a_sub_agent_that_ended_with_its_task_alone_reported_nothing() {
    let mut room = working();
    room.shows_run(Some(RUN));
    assert!(room.foot().is_some_and(|foot| foot.has_reported));
    room.hears(1, agent(RUN, "done"));
    assert!(room.foot().is_some_and(|foot| !foot.has_reported));
    let said = json!({ "messageId": "a", "text": "It is here." });
    room.hears(1, step(RUN, "text", said));
    assert!(room.foot().is_some_and(|foot| foot.has_reported));
    room.shows_run(None);
    assert_eq!(room.foot(), None);
}
