use std::path::PathBuf;

use rust_database::{Database, Entity, Layout};
use serde::{Deserialize, Serialize};

use crate::store::conversation::{
    Body, FILE, Open, StoredDelivery, StoredProgress, StoredSender, StoredSpeaker, StoredStep,
    StoredToolKind, read,
};
use crate::store::list::entities::{
    GROUP, Pick, StoredLevel, StoredNotesSeen, StoredPlacedBy, StoredStanding, StoredUnsent,
};
use crate::store::standing::{Briefing, PlacedBy, Placing, Standing};
use crate::store::tests::published::{FOLDER, no_older};
use crate::store::tests::support::{Scratch, open};
use crate::thread::ThreadId;
use crate::thread::transcript::Content;

const THREADS: &str = "#82203e44a5708828";
const ENTRIES: &str = "#7d69204e250db916";

#[derive(Entity, Serialize, Deserialize)]
#[entity(name = "threads", version = 5, upgrade = no_older)]
struct Thread {
    harness: String,
    folder: PathBuf,
    title: Option<String>,
    group: Option<u64>,
    picks: Vec<Pick>,
    unsent: StoredUnsent,
    started: bool,
    settled: bool,
    unseen: bool,
    created: u64,
    used: u64,
    last: u64,
    removed: bool,
    left_files: Vec<String>,
    parent: Option<u64>,
    creator: Option<StoredSender>,
    folded: bool,
    aside: bool,
    halted: bool,
    has_given_title: bool,
    notes_seen: Option<StoredNotesSeen>,
    mode_due: Option<StoredLevel>,
    standing: StoredStanding,
    line: String,
    since: u64,
    progress: String,
    is_risky: bool,
    placed_by: Option<StoredPlacedBy>,
    is_cut_off: bool,
    has_talked: bool,
}

#[derive(Entity, Serialize, Deserialize)]
#[entity(
    name = "entries",
    version = 9,
    upgrade = no_older,
    ascending(by_position = (thread, position))
)]
struct Entry {
    thread: u64,
    position: u64,
    harness: String,
    at: Option<u64>,
    content: Old,
}

#[derive(Layout, Serialize, Deserialize)]
#[allow(dead_code)]
enum Old {
    User {
        delivery: StoredDelivery,
        message: Option<String>,
        is_steered: bool,
        from: Option<StoredSender>,
    },
    Said {
        by: StoredSpeaker,
        message_id: Option<String>,
    },
    Tool {
        id: String,
        title: String,
        kind: StoredToolKind,
        progress: StoredProgress,
        body: Body,
        thread: Option<u64>,
    },
    Plan(Vec<StoredStep>),
    Page {
        title: String,
        height: u32,
        source: Option<PathBuf>,
    },
}

fn thread(parent: Option<u64>) -> Thread {
    Thread {
        harness: "fake".to_string(),
        folder: PathBuf::from(FOLDER),
        title: Some("Exporter".to_string()),
        group: None,
        picks: Vec::new(),
        unsent: StoredUnsent::Nothing,
        started: true,
        settled: false,
        unseen: true,
        created: 11,
        used: 12,
        last: 4,
        removed: false,
        left_files: Vec::new(),
        parent,
        creator: None,
        folded: false,
        aside: false,
        halted: false,
        has_given_title: true,
        notes_seen: None,
        mode_due: None,
        standing: StoredStanding::Ready,
        line: "Commit it?".to_string(),
        since: 50,
        progress: "2 of 3".to_string(),
        is_risky: true,
        placed_by: Some(StoredPlacedBy::Model),
        is_cut_off: false,
        has_talked: true,
    }
}

#[test]
fn a_thread_of_version_5_opens_as_no_task_with_its_place() {
    // TEST_POINT: an update must not lose a standing or make a task of an ordinary thread
    let layout = Thread::codec_id();
    assert!(layout.ends_with(THREADS), "{layout}");
    let scratch = Scratch::new();
    let database = Database::builder()
        .collection::<Thread>()
        .open_or_migrate(scratch.file(FILE), |_| {})
        .expect("a database of version 5");
    database
        .transaction(|tx| {
            let mut threads = tx.collection::<Thread>()?;
            threads.insert(2, GROUP, &thread(None))?;
            threads.insert(3, GROUP, &thread(Some(2)))
        })
        .expect("its thread");
    drop(database);

    for start in ["first", "second"] {
        let store = open(&scratch);
        assert!(store.is_saving(), "{start}");
        let record = store.thread(ThreadId(3)).expect("the thread");
        assert!(record.task.is_none() && !record.is_main, "{start}");
        assert_eq!(*record.briefing, Briefing::default(), "{start}");
        assert_eq!(
            (record.standing, &*record.line, record.since),
            (Standing::Ready, "Commit it?", 50),
            "{start}"
        );
        let placing = Placing {
            progress: "2 of 3".to_string(),
            is_risky: true,
            placed_by: Some(PlacedBy::Model),
            is_cut_off: false,
        };
        assert_eq!(record.placing, placing, "{start}");
        assert!(record.has_talked && record.unseen, "{start}");
        assert_eq!(record.parent, Some(ThreadId(2)), "{start}");
    }
}

fn entry(position: u64, content: Old) -> Entry {
    Entry {
        thread: 1,
        position,
        harness: "fake".to_string(),
        at: Some(70 + position),
        content,
    }
}

#[test]
fn entries_of_version_9_open_with_their_sender_and_time_and_as_no_task() {
    // TEST_POINT: a message of another agent from before must not get the frame of a task
    let layout = Entry::codec_id();
    assert!(layout.ends_with(ENTRIES), "{layout}");
    let scratch = Scratch::new();
    let database = Database::builder()
        .collection::<Entry>()
        .open_or_migrate(scratch.file(FILE), |_| {})
        .expect("a database of version 9");
    let message = Old::User {
        delivery: StoredDelivery::Delivered,
        message: Some("uuid-1".to_string()),
        is_steered: true,
        from: Some(StoredSender {
            thread: 4,
            title: "Columns".to_string(),
        }),
    };
    let page = Old::Page {
        title: "Chart".to_string(),
        height: 240,
        source: Some(PathBuf::from("/work/a/chart.html")),
    };
    database
        .transaction(|tx| {
            let mut entries = tx.collection::<Entry>()?;
            entries.insert(1, 1, &entry(1, message))?;
            entries.insert(2, 1, &entry(2, page))
        })
        .expect("its entries");
    drop(database);

    let database = Open::at(scratch.path()).expect("the database");
    let view = database.view().expect("a view");
    let kept = read(&view, 1).expect("the conversation");

    let [message, page] = &kept.entries[..] else {
        panic!("{} entries", kept.entries.len());
    };
    let Content::Text(text) = &message.content else {
        panic!("no message");
    };
    let from = text.from.as_ref().expect("its sender");
    assert_eq!((from.thread, &*from.title), (ThreadId(4), "Columns"));
    assert_eq!((text.how, text.is_steered), (None, true));
    assert_eq!(text.uuid.as_deref(), Some("uuid-1"));
    assert_eq!((message.at, page.at), (Some(71), Some(72)));
    assert!(matches!(&page.content, Content::Page(page) if page.title == "Chart"));
}
