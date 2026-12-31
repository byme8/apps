use rust_database::{Database, Entity};
use serde::{Deserialize, Serialize};

use super::super::support::Scratch;
use super::no_older;
use crate::store::conversation::{FILE, Open, read};
use crate::thread::session::SessionState;

#[derive(Entity, Serialize, Deserialize)]
#[entity(
    name = "sessions",
    version = 3,
    upgrade = no_older,
    unique(of_harness = (thread, harness))
)]
struct SessionOfVersion3 {
    thread: u64,
    harness: String,
    session: String,
    mark: Option<String>,
    sent: Vec<String>,
    seen: u64,
    is_to_fork: bool,
    has_symbols: bool,
}

#[test]
fn a_session_of_version_3_opens_with_every_field() {
    // TEST_POINT: an update of Harness goes on with every session, and its agent was promised no report of a run
    let scratch = Scratch::new();
    let new = SessionState {
        id: "session-1".to_string(),
        mark: Some("mark-1".to_string()),
        sent: vec!["sent-1".to_string(), "sent-2".to_string()],
        seen: 9,
        is_to_fork: true,
        has_symbols: true,
        promised: Vec::new(),
    };
    let old = SessionOfVersion3 {
        thread: 3,
        harness: "fake".to_string(),
        session: new.id.clone(),
        mark: new.mark.clone(),
        sent: new.sent.clone(),
        seen: new.seen,
        is_to_fork: new.is_to_fork,
        has_symbols: new.has_symbols,
    };
    let database = Database::builder()
        .collection::<SessionOfVersion3>()
        .open_or_migrate(scratch.file(FILE), |_| {})
        .expect("a database of an earlier version");
    database
        .transaction(|tx| tx.collection::<SessionOfVersion3>()?.insert(1, 3, &old))
        .expect("its session");
    drop(database);

    let database = Open::at(scratch.path()).expect("the database");
    let view = database.view().expect("a view");
    let kept = read(&view, 3).expect("the conversation");

    assert_eq!(kept.sessions, [("fake".to_string(), new)].into());
}
