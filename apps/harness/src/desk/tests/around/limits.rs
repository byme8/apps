use serde_json::json;

use super::{SECOND, pick, two_agents};
use crate::desk::tests::fixture::FIRST;
use crate::link::compose::message_box::BoxAct;
use crate::link::intent::Intent;
use crate::server::event::Event;
use crate::thread::ThreadId;

fn live(used: u8) -> Event {
    let window = json!({ "id": "week", "kind": "weekly", "label": "Weekly", "used": used });
    let update = json!({ "event": "limits", "data": { "windows": [window] } });
    Event::Update {
        thread: ThreadId(1),
        update: serde_json::from_value(update).expect("an update"),
    }
}

#[test]
fn a_late_live_update_belongs_to_the_agent_that_the_thread_leaves() {
    let mut app = two_agents();
    app.starts_turn("go");
    app.update(1, crate::desk::tests::support::ended());
    assert_eq!(app.room.details().agent, FIRST);
    let (agent, model) = (SECOND.to_string(), Some("wide".to_string()));
    let act = BoxAct::PickAgent { agent, model };
    app.room.intend(Intent::Compose { thread: 1, act });
    app.room.desk.route(live(70));
    let read = |app: &crate::desk::tests::hand::App| {
        let agents = app.room.desk.limits_shown().agents.into_iter();
        let read = agents.map(|agent| agent.reading.is_some());
        read.collect::<Vec<_>>()
    };
    assert_eq!(read(&app), [true, false]);

    app.settle();
    app.room.desk.route(live(20));
    assert_eq!(read(&app), [true, true]);
    assert_eq!(app.room.details().agent, SECOND);
    pick(&mut app, FIRST, Some("large"));
    assert_eq!(app.room.details().agent, FIRST);
}
