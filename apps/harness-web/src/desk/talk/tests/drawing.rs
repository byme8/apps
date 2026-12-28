use std::sync::Arc;

use serde_json::{Value, json};

use super::Room;
use crate::link::body::{Body, Part};
use crate::link::change::{Asks, Counts, Row, Shape};
use crate::thread::ThreadId;
use crate::thread::message::{Message, Sender};
use crate::thread::transcript::{Content, Entry};

fn edit(id: &str, new: &str) -> Value {
    let diff = json!({ "path": format!("/work/src/{id}.rs"), "old": "one\n", "new": new });
    json!({
        "id": id,
        "title": "Edit",
        "kind": "edit",
        "status": "completed",
        "content": [{ "kind": "diff", "value": diff }],
    })
}

fn counts(added: u32, removed: u32) -> Option<Counts> {
    Some(Counts { added, removed })
}

impl Room {
    fn shape(&self) -> &Shape {
        self.talk.view(None).expect("the thread").shape
    }

    fn counts(&self, key: u64) -> Option<Counts> {
        match self.row(key) {
            Row::Tool { counts, .. } => counts,
            _ => panic!("a tool"),
        }
    }

    fn body(&self, key: u64) -> Option<Arc<Body>> {
        self.talk.view(None)?.bodies.get(&key).cloned()
    }

    fn patch(&self, key: u64) -> Option<String> {
        match self.body(key)?.parts.first() {
            Some(Part::Diff { patch, .. }) => patch.clone(),
            _ => panic!("a change"),
        }
    }
}

#[test]
fn a_closed_row_gets_its_counts_and_no_patch() {
    let mut room = Room::working();
    let key = room.uses(edit("list", "one\ntwo\n"));
    room.talk.draw();
    assert_eq!((room.counts(key), room.talk.drawn_in(None, key)), (None, 0));
    room.compares();
    assert_eq!(
        (room.counts(key), room.talk.drawn_in(None, key)),
        (counts(1, 0), 1)
    );
    assert_eq!(room.body(key), None);

    room.talk.thread.know(Arc::default());
    room.uses(json!({ "id": "list", "title": "Edit again" }));
    room.talk.draw();
    assert_eq!(room.counts(key), counts(1, 0));
}

#[test]
fn many_diffs_are_counted_in_parts_with_the_newest_first() {
    let mut room = Room::working();
    let keys: Vec<u64> = (0..60)
        .map(|at| room.uses(edit(&at.to_string(), "two\n")))
        .collect();
    room.talk.draw();
    room.compares();
    let known = |room: &Room| keys.iter().map(|key| room.counts(*key).is_some()).collect();
    let first: Vec<bool> = known(&room);
    assert_eq!(first, [vec![false; 10], vec![true; 50]].concat());
    room.compares();
    let all: Vec<bool> = known(&room);
    assert_eq!(all, [true; 60]);
}

#[test]
fn a_patch_is_made_when_a_row_is_unfolded_and_forgotten_when_it_folds() {
    let mut room = Room::working();
    let key = room.uses(edit("list", "two\n"));
    room.talk.unfold_in(None, key);
    room.talk.draw();
    assert_eq!(room.patch(key), None);
    room.compares();
    let patch = "--- list.rs\n+++ list.rs\n@@ -1 +1 @@\n-one\n+two\n";
    assert_eq!(room.patch(key).as_deref(), Some(patch));
    assert_eq!(room.counts(key), counts(1, 1));

    let shown = room.body(key).expect("a body");
    room.talk.draw();
    assert!(
        room.body(key)
            .is_some_and(|body| Arc::ptr_eq(&body, &shown))
    );

    room.talk.fold_in(None, key);
    room.talk.draw();
    assert_eq!(room.body(key), None);
    room.talk.unfold_in(None, key);
    room.talk.draw();
    assert_eq!(room.patch(key), None);
    room.compares();
    assert_eq!(room.patch(key).as_deref(), Some(patch));
}

#[test]
fn the_call_of_an_open_request_is_unfolded_until_it_is_answered() {
    let mut room = Room::working();
    let tool = json!({
        "id": "list",
        "title": "List",
        "kind": "execute",
        "input": [{ "kind": "command", "value": "ls" }, { "kind": "fields", "value": "a: 1" }],
    });
    let choices = json!([{ "id": "yes", "name": "Yes", "allows": true }]);
    let asked = json!({ "request": 1, "tool": tool, "choices": choices });
    room.hears("permission", asked);
    room.talk.draw();
    let key = room.key("list");
    let body = room.body(key).expect("a body");
    assert_eq!(body.command.as_deref(), Some("ls"));
    assert_eq!(body.fields.as_deref(), Some("a: 1"));
    let Row::Tool { asks, .. } = room.row(key) else {
        panic!("a tool");
    };
    assert_eq!(asks, Some(Asks::Permission));

    room.talk.answer(1, "yes");
    room.talk.draw();
    assert_eq!(room.body(key), None);
}

#[test]
fn a_row_shows_the_path_inside_the_folder_unless_its_title_has_it() {
    let mut room = Room::working();
    let mut path = |title: &str, path: &str| {
        let key = room.uses(json!({ "id": "1", "title": title, "paths": [path] }));
        room.talk.draw();
        match room.row(key) {
            Row::Tool { title, path, .. } => (title, path),
            _ => panic!("a tool"),
        }
    };
    let shown = |title: &str, path: &str| (title.to_string(), Some(path.to_string()));
    assert_eq!(path("Read", "/work/src/a.rs"), shown("Read", "src/a.rs"));
    assert_eq!(path("Read", "/else/a.rs"), shown("Read", "/else/a.rs"));
    assert_eq!(path("Read", "/work"), shown("Read", "/work"));
    let titled = ("Read src/a.rs now".to_string(), None);
    assert_eq!(path("Read\nsrc/a.rs\nnow", "/work/src/a.rs").1, None);
    assert_eq!(path("Read src/a.rs\nnow", "/work/src/a.rs"), titled);
}

#[test]
fn a_row_of_another_thread_leads_there_while_that_thread_is_known() {
    let mut room = Room::working();
    let tool = json!({ "id": "1", "title": "Starts", "status": "completed", "thread": 7 });
    let key = room.uses(tool);
    let linked = |room: &Room| match room.row(key) {
        Row::Tool { thread, .. } => thread,
        _ => panic!("a tool"),
    };
    room.talk.unfold_in(None, key);
    room.talk.draw();
    let drawn = room.talk.drawn_in(None, key);
    assert_eq!((linked(&room), room.body(key).is_some()), (None, true));

    room.knows(7);
    room.talk.draw();
    assert_eq!((linked(&room), room.body(key)), (Some(7), None));
    assert_ne!(room.talk.drawn_in(None, key), drawn);
}

#[test]
fn finished_calls_form_a_run_and_the_reply_ends_the_turn() {
    let mut room = Room::working();
    let first = room.uses(json!({ "id": "a", "kind": "execute", "status": "completed" }));
    let last = room.uses(json!({ "id": "b", "kind": "execute", "status": "completed" }));
    room.hears("text", json!({ "messageId": null, "text": "Done." }));
    room.talk.draw();
    let [run] = &room.shape().runs[..] else {
        panic!("one run");
    };
    assert_eq!((run.first, run.last), (first, last));
    assert_eq!(run.text, "Ran 2 commands");
    assert!(room.shape().ends.is_empty());

    room.hears("turnEnded", json!({ "reason": "endTurn" }));
    room.talk.draw();
    let reply = room.talk.thread.transcript().last();
    assert_eq!(room.shape().ends, [reply]);
}

#[test]
fn a_message_of_a_thread_is_drawn_again_when_that_thread_is_renamed_or_gone() {
    let mut room = Room::opened();
    let from = Some(Sender {
        thread: ThreadId(7),
        title: "Before".to_string(),
    });
    let message = Message {
        from,
        ..Message::plain("done")
    };
    assert!(room.talk.submit(message));
    room.knows(7);
    room.talk.draw();
    let entries = room.talk.thread.transcript().entries();
    let is_text = |entry: &&Entry| matches!(entry.content, Content::Text(_));
    let sent = entries.iter().find(is_text);
    let key = sent.expect("the message").key;
    let drawn = |room: &Room| room.talk.drawn_in(None, key);
    assert_eq!(drawn(&room), 0);

    room.talk.know(Arc::default());
    room.talk.draw();
    assert_eq!(drawn(&room), 1);
}
