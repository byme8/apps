use std::path::PathBuf;

use rust_database::{Database, Entity, Layout};
use serde::{Deserialize, Serialize};

use crate::store::conversation::{FILE, StoredSender};
use crate::store::list::entities::{GROUP, Pick, StoredLevel, StoredNotesSeen, StoredUnsent};
use crate::store::standing::{Placing, Standing, WAS_CLOSED};
use crate::store::tests::published::{FOLDER, no_older};
use crate::store::tests::support::{Scratch, open};
use crate::thread::ThreadId;

const USED: u64 = 12;
const SINCE: u64 = 50;
const LAYOUT: &str = "#3cf95904ae2e5a10";

#[derive(Entity, Serialize, Deserialize)]
#[entity(name = "threads", version = 4, upgrade = no_older)]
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
    standing: Old,
    line: String,
    since: u64,
}

#[derive(Layout, Serialize, Deserialize, Clone, Copy)]
enum Old {
    Waiting,
    Working,
    Question,
    Result,
    Reply,
    Stopped,
    Failed,
    Done,
}

fn thread(standing: Old, line: &str, last: u64) -> Thread {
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
        used: USED,
        last,
        removed: false,
        left_files: Vec::new(),
        parent: None,
        creator: None,
        folded: false,
        aside: false,
        halted: false,
        has_given_title: true,
        notes_seen: None,
        mode_due: None,
        standing,
        line: line.to_string(),
        since: SINCE,
    }
}

fn kept(old: &[(Old, &str)]) -> Scratch {
    let scratch = Scratch::new();
    let database = Database::builder()
        .collection::<Thread>()
        .open_or_migrate(scratch.file(FILE), |_| {})
        .expect("a database of version 4");
    database
        .transaction(|tx| {
            let mut threads = tx.collection::<Thread>()?;
            for (id, (standing, line)) in (1..).zip(old) {
                threads.insert(id, GROUP, &thread(*standing, line, id % 3))?;
            }
            Ok(())
        })
        .expect("its threads");
    scratch
}

#[test]
fn threads_of_version_4_get_the_standings_of_the_five_columns() {
    // TEST_POINT: R9, only what the user marked is Done, and what was cut off is Ready
    assert!(
        Thread::codec_id().ends_with(LAYOUT),
        "{}",
        Thread::codec_id()
    );
    let old = [
        (Old::Waiting, ""),
        (Old::Question, "which?"),
        (Old::Result, "found"),
        (Old::Reply, "said"),
        (Old::Stopped, "Stopped by you"),
        (Old::Stopped, WAS_CLOSED),
        (Old::Failed, "529"),
        (Old::Done, "good"),
    ];
    let now = [
        (Standing::Waiting, SINCE),
        (Standing::Reply, USED),
        (Standing::Reply, USED),
        (Standing::Reply, USED),
        (Standing::Reply, USED),
        (Standing::Ready, USED),
        (Standing::Failed, SINCE),
        (Standing::Done, SINCE),
    ];
    let scratch = kept(&old);
    for start in ["first", "second"] {
        let store = open(&scratch);
        assert!(store.is_saving(), "{start}");
        for (id, ((_, line), (standing, since))) in (1..).zip(old.iter().zip(now)) {
            let record = store.thread(ThreadId(id)).expect("the thread");
            let told = format!("{start} start, thread {id}");
            assert_eq!(
                (record.standing, &*record.line),
                (standing, *line),
                "{told}"
            );
            assert_eq!((record.since, record.used), (since, USED), "{told}");
            let placing = Placing {
                is_cut_off: *line == WAS_CLOSED,
                ..Placing::default()
            };
            assert_eq!(record.placing, placing, "{told}");
            assert_eq!(record.has_talked, id % 3 > 0, "{told}");
            assert!(record.unseen, "{told}");
        }
    }
}

#[test]
fn a_thread_of_version_4_that_worked_was_cut_off() {
    // TEST_POINT: R30
    let scratch = kept(&[(Old::Working, "")]);
    let store = open(&scratch);
    let record = store.thread(ThreadId(1)).expect("the thread");
    assert_eq!(
        (record.standing, &*record.line),
        (Standing::Ready, WAS_CLOSED)
    );
    assert!(record.placing.is_cut_off && record.has_talked);
    assert!(record.since > SINCE);
}
