use std::fs;
use std::path::{Path, PathBuf};

use super::support::{Scratch, flush, open};
use crate::store::conversation::{Open, Save, read};
use crate::store::{Doing, Store, list_in, removal};
use crate::thread::ThreadId;
use crate::thread::message::{Message, MessageId, Outgoing};
use crate::thread::pins::{By, Pin, What};
use crate::thread::topics::TopicsChange;
use crate::thread::transcript::{Delivery, Transcript};

const WORD: &str = "xylophonequartz";
const MANY: usize = 300;
const REMOVED: usize = 100;

pub(super) fn holds(folder: &Path, word: &str) -> bool {
    let entries = fs::read_dir(folder).expect("the data folder");
    entries.flatten().any(|entry| {
        let path = entry.path();
        if path.is_dir() {
            return holds(&path, word);
        }
        let bytes = fs::read(path).expect("a file of the data folder");
        bytes
            .windows(word.len())
            .any(|part| part == word.as_bytes())
    })
}

fn thread_with_the_word(store: &mut Store) -> ThreadId {
    let id = store.new_thread("claude", Path::new("/work"));
    store.edit(id, |record| {
        record.started = true;
        record.title = Some(format!("About {WORD}"));
        record.unsent.text = format!("more on {WORD}");
    });
    let mut transcript = Transcript::default();
    let outgoing = Outgoing {
        id: MessageId(1),
        uuid: "uuid-1".to_string(),
        message: Message::plain(&format!("find {WORD}")),
        context: None,
    };
    transcript.say(&outgoing, Delivery::Delivered);
    store.conversations().save(Save {
        thread: id,
        harness: "claude".to_string(),
        folder: PathBuf::from("/work"),
        collected: transcript.collect(),
        sessions: Vec::new(),
        topics: TopicsChange::default(),
        pins: Some(vec![Pin {
            name: format!("Steps of {WORD}"),
            by: By::User,
            updated: 1,
            what: What::Note {
                text: format!("build {WORD}"),
                entry: None,
            },
        }]),
        unsent: None,
        sub_agents: Vec::new(),
    });
    flush(store);
    id
}

#[test]
fn a_removed_conversation_is_in_no_file_after_the_next_start() {
    // TEST_POINT: R13, Remove means that the text is gone from the disk, not only from the list
    let scratch = Scratch::new();
    let mut store = open(&scratch);
    let id = thread_with_the_word(&mut store);
    assert!(holds(scratch.path(), WORD));
    store.remove(id);
    flush(&store);
    drop(store);

    let again = open(&scratch);
    flush(&again);
    drop(again);

    assert!(!holds(scratch.path(), WORD));
}

#[test]
fn a_removal_that_was_cut_short_is_finished_at_the_next_start() {
    // TEST_POINT: R14, a crash right after Remove must not bring the thread back
    let scratch = Scratch::new();
    let mut store = open(&scratch);
    let id = thread_with_the_word(&mut store);
    drop(store);
    let database = Open::at(scratch.path()).expect("the database");
    assert!(removal::mark(&database, id.0, &[]).expect("a mark"));
    drop(database);
    assert!(holds(scratch.path(), WORD));

    let again = open(&scratch);

    assert!(again.saved().threads.is_empty());
    flush(&again);
    drop(again);
    assert!(list_in(scratch.path()).threads.is_empty());
    let database = Open::at(scratch.path()).expect("the database");
    let view = database.view().expect("a view");
    let left = read(&view, id.0).expect("a conversation");
    assert!(left.entries.is_empty());
    assert!(!holds(scratch.path(), WORD));
}

#[test]
fn what_was_removed_before_the_start_is_erased_with_the_list_already_there() {
    let scratch = Scratch::new();
    let mut store = open(&scratch);
    let removed: Vec<ThreadId> = (0..MANY)
        .map(|_| {
            let id = store.new_thread("claude", Path::new("/work"));
            store.edit(id, |record| record.started = true);
            id
        })
        .collect();
    flush(&store);
    drop(store);
    let database = Open::at(scratch.path()).expect("the database");
    for id in &removed[..REMOVED] {
        assert!(removal::mark(&database, id.0, &[]).expect("a mark"));
    }
    drop(database);

    let store = open(&scratch);
    let mut is_erasing = false;
    while !is_erasing {
        is_erasing = matches!(store.doing(), Some((Doing::Erasing, _)));
        assert!(is_erasing || store.doing().is_some() || store.is_listed());
    }
    flush(&store);
    assert_eq!(store.doing(), None);
    assert_eq!(store.saved().threads.len(), MANY - REMOVED);
}
