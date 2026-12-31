use serde_json::json;

use super::{text, turn};
use crate::desk::tests::hand::launch;
use crate::thread::transcript::{Content, Speaker};

const LINE: &str = "Context compacted automatically: 167,412 → 21,600 tokens";

#[test]
fn a_compaction_stands_where_it_happened_and_after_a_restart_too() {
    // TEST_POINT: the reader sees which messages the agent has only as a summary
    let mut app = launch(1, &[1], |_| {});
    turn(&mut app, "the word is walrus", "noted");
    app.starts_turn("go on");
    app.update(1, text("before"));
    let data = json!({ "id": "c1", "automatic": true, "before": 167_412 });
    let told = json!({ "event": "compacted", "data": data });
    app.update(1, told);
    for used in [167_900, 21_600, 27_000] {
        let usage = json!({ "used": used, "size": 200_000 });
        app.update(1, json!({ "event": "usage", "data": usage }));
    }
    app.update(1, text("after"));
    let summary = json!({ "id": "c1", "text": "Kept.\n\nAll of it." });
    app.update(1, json!({ "event": "summary", "data": summary }));
    app.update(1, super::ended());

    let app = app.restart();

    let whole = format!("{LINE}\n\nKept.\n\nAll of it.");
    let said = app.room.said_by(1);
    let expected = [
        "the word is walrus",
        "noted",
        "go on",
        "before",
        &whole,
        "after",
    ];
    assert_eq!(said, expected);
    let entries = app.room.talk_of(1).thread.transcript().entries();
    let speaker = entries.iter().find_map(|entry| match &entry.content {
        Content::Text(text) if text.text == whole => Some(text.speaker),
        _ => None,
    });
    assert_eq!(speaker, Some(Speaker::Compaction));
}
