use std::collections::HashMap;
use std::path::PathBuf;

use rust_database::Query;
use serde_json::{Value, json};

use super::support::{Scratch, png};
use crate::server::event::{ConfigOption, NamedValue, ValueGroup};
use crate::store::conversation::entities::{Piece, StoredEntry};
use crate::store::conversation::{
    self, Offered, Open, Save, all, joined, keep_offer, pieces_of, read, read_offer,
};
use crate::store::images;
use crate::thread::ThreadId;
use crate::thread::context::promised::Promise;
use crate::thread::message::{ImageFile, Message, MessageId, Outgoing};
use crate::thread::opening::offer::Offer;
use crate::thread::session::SessionState;
use crate::thread::topics::TopicsChange;
use crate::thread::transcript::{Content, Delivery, Entry, Transcript};

const THREAD: ThreadId = ThreadId(1);
const HARNESS: &str = "claude";
const LARGE: usize = 3 * 1024 * 1024;

fn save(transcript: &mut Transcript, session: Option<SessionState>) -> Save {
    Save {
        thread: THREAD,
        harness: "claude".to_string(),
        folder: PathBuf::from("/work"),
        collected: transcript.collect(),
        sessions: session
            .map(|session| (HARNESS.to_string(), session))
            .into_iter()
            .collect(),
        topics: TopicsChange::default(),
        pins: None,
        unsent: None,
        sub_agents: Vec::new(),
    }
}

fn session() -> SessionState {
    SessionState {
        id: "session-1".to_string(),
        mark: Some("mark-1".to_string()),
        sent: vec!["uuid-1".to_string()],
        seen: 5,
        is_to_fork: false,
        has_symbols: true,
        promised: vec![Promise {
            id: "run-1".to_string(),
            name: "Check the pictures".to_string(),
            told_with: Some("sent-1".to_string()),
        }],
    }
}

fn take(transcript: &mut Transcript, update: Value) {
    let update = serde_json::from_value(update).expect("an update in the server's shape");
    assert!(transcript.take(update).is_none());
}

fn say(transcript: &mut Transcript, images: Vec<ImageFile>) {
    let message = Message {
        text: "look at this".to_string(),
        images,
        ..Message::default()
    };
    let outgoing = Outgoing {
        id: MessageId(1),
        uuid: "uuid-1".to_string(),
        message,
        context: None,
    };
    transcript.say(&outgoing, Delivery::Delivered);
}

fn chunk(kind: &str, text: &str) -> Value {
    json!({ "event": kind, "data": { "messageId": "reply-1", "text": text } })
}

fn shape(entry: &Entry) -> (u64, String) {
    let mut content = entry.content.clone();
    if let Content::Text(text) = &mut content {
        text.sent = None;
    }
    (entry.key, format!("{content:?}"))
}

fn offer() -> Offer {
    let value = NamedValue {
        value: "large".to_string(),
        name: "Large".to_string(),
        description: Some("The large one".to_string()),
        efforts: None,
        lacks: Vec::new(),
    };
    let option = ConfigOption {
        id: "model".to_string(),
        name: "Model".to_string(),
        description: None,
        value: None,
        running: None,
        groups: vec![ValueGroup {
            name: None,
            values: vec![value],
        }],
    };
    Offer {
        options: vec![option],
        commands: Vec::new(),
    }
}

#[test]
fn entries_a_picture_the_session_and_an_offer_come_back_unchanged() {
    // TEST_POINT: Harness's copy is the only one that counts, so nothing may change on the way
    let scratch = Scratch::new();
    let picture = images::keep(scratch.path(), THREAD, &png()).expect("a kept picture");
    let mut transcript = Transcript::default();
    say(&mut transcript, vec![picture.clone()]);
    take(&mut transcript, chunk("thought", "hm"));
    take(&mut transcript, chunk("text", "Ось відповідь."));
    let output = "x".repeat(LARGE);
    take(
        &mut transcript,
        json!({ "event": "tool", "data": {
            "id": "tool-1", "title": "Read it", "kind": "read", "status": "completed",
            "paths": ["/work/a"], "content": [{ "kind": "text", "value": output }],
        }}),
    );
    take(
        &mut transcript,
        json!({ "event": "plan", "data": [{ "text": "First", "progress": "pending" }] }),
    );
    transcript.note("Stopped");
    let written: Vec<_> = transcript.entries().iter().map(shape).collect();
    let open = Open::at(scratch.path()).expect("a database");
    conversation::write(&open, &save(&mut transcript, Some(session()))).expect("a save");
    let offered = Offered {
        harness: "claude".to_string(),
        folder: "/work".to_string(),
        at: 1,
        offer: offer(),
    };
    keep_offer(&open, &offered).expect("a kept offer");
    drop(open);

    let again = Open::at(scratch.path()).expect("the same database");
    let view = again.view().expect("a view");
    let kept = read(&view, THREAD.0).expect("a conversation");

    let found: Vec<_> = kept.entries.iter().map(shape).collect();
    assert_eq!(found.len(), written.len());
    for (found, written) in found.iter().zip(&written) {
        assert!(found == written, "entry {} changed", written.0);
    }
    assert_eq!(kept.last, transcript.last());
    assert_eq!(kept.sessions.get(HARNESS), Some(&session()));
    let stored = read_offer(&view, "claude", "/work").expect("an offer");
    assert_eq!(stored.map(|stored| stored.offer), Some(offer()));
    let file = images::folder_in(scratch.path()).join(&picture.0);
    assert_eq!(std::fs::read(file).expect("the picture"), png());
}

#[test]
fn a_save_that_changes_nothing_writes_nothing() {
    // TEST_POINT: a save every second of a turn must not grow the file with copies of the same
    let scratch = Scratch::new();
    let mut transcript = Transcript::default();
    take(
        &mut transcript,
        json!({ "event": "tool", "data": {
            "id": "tool-1", "title": "Run", "kind": "execute", "status": "completed",
        }}),
    );
    let open = Open::at(scratch.path()).expect("a database");
    let first = save(&mut transcript, Some(session()));
    conversation::write(&open, &first).expect("a save");
    let before = open.view().expect("a view").revision();

    conversation::write(&open, &first).expect("the same save");
    conversation::write(&open, &save(&mut transcript, Some(session()))).expect("an empty save");

    assert_eq!(open.view().expect("a view").revision(), before);
}

#[test]
fn a_reply_that_streams_is_never_rewritten_and_reads_back_whole() {
    // TEST_POINT: D17, a reply saved many times must leave no old versions behind
    let scratch = Scratch::new();
    let open = Open::at(scratch.path()).expect("a database");
    let mut transcript = Transcript::default();
    let mut said = String::new();
    let mut entry_version = None;
    let mut versions = HashMap::new();

    for number in 0..50 {
        let more = format!("word {number} ");
        said.push_str(&more);
        take(&mut transcript, chunk("text", &more));
        conversation::write(&open, &save(&mut transcript, None)).expect("a save");

        let view = open.view().expect("a view");
        let entries = Query::<StoredEntry>::range::<u64>("by_position", THREAD.0, ..);
        let entries = all(&view, entries).expect("the entries");
        assert_eq!(entries.len(), 1);
        let version = entries[0].version;
        assert_eq!(*entry_version.get_or_insert(version), version);
        let pieces = all::<Piece>(&view, pieces_of(THREAD.0, 1)).expect("the pieces");
        assert_eq!(pieces.len(), number + 1);
        for row in pieces {
            let first = versions.entry(row.id.raw()).or_insert(row.version);
            assert_eq!(*first, row.version);
        }
    }

    let kept = read(&open.view().expect("a view"), THREAD.0).expect("a conversation");
    let Content::Text(text) = &kept.entries[0].content else {
        panic!("not a reply");
    };
    assert_eq!(text.text, said);
}

fn piece(start: u64, text: &str) -> Piece {
    Piece {
        thread: THREAD.0,
        entry: 3,
        generation: 0,
        start,
        text: text.to_string(),
    }
}

#[test]
fn a_part_that_was_saved_twice_gives_its_text_once_and_a_gap_is_an_error() {
    // TEST_POINT: a save that was tried again must not double a reply, nor hide a missing part
    let repeated = vec![piece(0, "Hello"), piece(5, " wor"), piece(5, " world")];
    let reversed = vec![piece(0, "Hello"), piece(5, " world"), piece(5, " wor")];
    for pieces in [repeated, reversed] {
        assert_eq!(joined(3, 0, pieces).expect("a text"), "Hello world");
    }

    let missing = joined(3, 0, vec![piece(0, "Hello"), piece(7, "rld")]);

    let error = missing.expect_err("a gap").to_string();
    assert!(error.contains("a part of entry 3 is missing"), "{error}");
}
