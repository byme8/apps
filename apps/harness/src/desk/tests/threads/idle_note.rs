use serde_json::{Value, json};

use crate::desk::tests::Room;
use crate::desk::tests::support::{ended, said};
use crate::desk::timers::Purpose;
use crate::thread::ThreadId;

fn task(id: &str, name: &str, state: &str) -> Value {
    json!({ "id": id, "kind": "command", "name": name, "state": state, "started": 1 })
}

fn closed_while(tasks: &[Value]) -> Vec<String> {
    let mut room = Room::with(2, Some(1));
    room.starts_turn("go");
    room.hears(1, said("An answer."));
    room.hears(1, json!({ "event": "tasks", "data": { "list": tasks } }));
    room.hears(1, ended());
    room.goes_to(2);
    room.is_due(Purpose::Idle(ThreadId(1)));
    assert_eq!(room.closed(), [1]);
    room.has_ended(1);
    room.said_by(1)
}

#[test]
fn an_idle_thread_names_the_work_that_its_closing_ends() {
    let said = closed_while(&[
        task("a", "bun run dev", "working"),
        task("b", "sleep 1", "done"),
        task("c", "tail -f log", "working"),
    ]);
    let note = "Ended in the background, because this conversation was idle: \u{201C}bun run dev\u{201D}, \u{201C}tail -f log\u{201D}";
    assert_eq!(said, ["go", "An answer.", note]);
}

#[test]
fn an_idle_thread_without_work_closes_without_a_note() {
    let said = closed_while(&[task("b", "sleep 1", "done")]);
    assert_eq!(said, ["go", "An answer."]);
}
