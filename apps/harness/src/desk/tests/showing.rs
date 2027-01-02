use flume::Receiver;
use serde_json::Value;

use super::Room;
use crate::desk::{Note, WindowName};
use crate::link::change::Batch;
use crate::link::intent::Intent;

const WHOLE: [&str; 35] = [
    "appearance",
    "sidebar",
    "folders",
    "list",
    "titles",
    "note",
    "dialog",
    "finding",
    "reach",
    "apparatus",
    "board",
    "boardLanes",
    "boardHere",
    "boardGoing",
    "leading",
    "large",
    "sidePanel",
    "sidePanelText",
    "details",
    "run",
    "citations",
    "messageBox",
    "options",
    "commands",
    "foundFiles",
    "drag",
    "newTask",
    "limits",
    "terminal",
    "device",
    "head",
    "standing",
    "composed",
    "picture",
    "shape",
];

impl Room {
    pub(super) fn subscribes(&mut self) -> Receiver<Batch> {
        let (changes, batches) = flume::unbounded();
        self.desk.take(Note::Subscribe {
            window: WindowName::Main,
            send: Box::new(move |batch| changes.send(batch).is_ok()),
        });
        self.desk.show();
        batches
    }
}

pub(super) fn kinds(batch: &Batch) -> Vec<String> {
    let written = serde_json::to_value(&batch.changes).expect("a batch");
    let changes = written.as_array().into_iter().flatten();
    let kinds = changes.filter_map(|change| change.get("kind").and_then(Value::as_str));
    kinds.map(str::to_string).collect()
}

#[test]
fn a_window_first_gets_everything_and_then_only_what_changed() {
    let mut room = Room::new();
    let batches = room.subscribes();
    let first = batches.try_recv().expect("a batch");
    assert_eq!((first.number, first.whole), (1, true));
    assert_eq!(kinds(&first), WHOLE);

    room.desk.show();
    assert!(batches.try_recv().is_err());

    room.talk_mut().draft.put_first("back".to_string());
    room.desk.show();
    let second = batches.try_recv().expect("a batch");
    assert_eq!((second.number, second.whole), (2, false));
    assert_eq!(kinds(&second), ["composed"]);

    room.intend(Intent::Again);
    room.desk.show();
    let third = batches.try_recv().expect("a batch");
    assert_eq!((third.number, third.whole), (3, true));
    assert_eq!(kinds(&third), WHOLE);
}

#[test]
fn a_new_page_of_a_window_takes_the_place_of_the_old_one() {
    let mut room = Room::new();
    let old = room.subscribes();
    let new = room.subscribes();
    assert_eq!(old.try_iter().count(), 1);
    assert_eq!(new.try_iter().count(), 1);
    assert!(old.is_disconnected());
}
