use std::path::{Path, PathBuf};

use super::support::{Scratch, flush, open};
use crate::store::conversation::{Open, Save, read};
use crate::store::pages::{self, PageFile};
use crate::store::{Store, removal};
use crate::thread::ThreadId;
use crate::thread::topics::TopicsChange;
use crate::thread::transcript::Transcript;
use crate::thread::transcript::page::Page;

const HTML: &[u8] = b"<p>A page</p>";

struct Shown {
    thread: ThreadId,
    page: PageFile,
    note: PageFile,
}

fn kept(scratch: &Scratch, thread: ThreadId, entry: u64) -> PageFile {
    let file = PageFile { thread, entry };
    pages::write(scratch.path(), file, HTML).expect("a kept page");
    file
}

fn exists(scratch: &Scratch, file: PageFile) -> bool {
    file.path(scratch.path()).exists()
}

fn thread_with_a_page(scratch: &Scratch, store: &mut Store) -> Shown {
    let thread = store.new_thread("claude", Path::new("/work"));
    store.edit(thread, |record| record.started = true);
    let mut transcript = Transcript::default();
    transcript.note("a note");
    let key = transcript.reserve();
    let page = Page {
        title: "A page".to_string(),
        height: 240,
        source: None,
    };
    transcript.show_page(key, page);
    store.conversations().save(Save {
        thread,
        harness: "claude".to_string(),
        folder: PathBuf::from("/work"),
        collected: transcript.collect(),
        sessions: Vec::new(),
        topics: TopicsChange::default(),
        pins: None,
        unsent: None,
        sub_agents: Vec::new(),
    });
    flush(store);
    Shown {
        thread,
        page: kept(scratch, thread, key),
        note: PageFile {
            thread,
            entry: key - 1,
        },
    }
}

#[test]
fn a_removed_thread_takes_all_its_page_files_and_no_others() {
    let scratch = Scratch::new();
    let mut store = open(&scratch);
    let shown = thread_with_a_page(&scratch, &mut store);
    let unsaved = kept(&scratch, shown.thread, 99);
    let of_another = kept(&scratch, ThreadId(shown.thread.0 * 10), 1);

    store.remove(shown.thread);
    flush(&store);

    assert!(!exists(&scratch, shown.page));
    assert!(!exists(&scratch, unsaved));
    assert!(exists(&scratch, of_another));
}

#[test]
fn a_removal_cut_short_after_the_entries_still_deletes_the_page_file() {
    let scratch = Scratch::new();
    let mut store = open(&scratch);
    let shown = thread_with_a_page(&scratch, &mut store);
    drop(store);
    let thread = shown.thread.0;
    let database = Open::at(scratch.path()).expect("the database");
    assert!(removal::mark(&database, thread, &[]).expect("a mark"));
    let entries = || {
        let view = database.view().expect("a view");
        read(&view, thread).expect("a conversation").entries.len()
    };
    while entries() > 0 {
        removal::erase_some(&database, scratch.path(), thread).expect("a step");
    }
    drop(database);
    assert!(exists(&scratch, shown.page));

    let again = open(&scratch);
    flush(&again);

    assert!(!exists(&scratch, shown.page));
    assert!(again.saved().threads.is_empty());
}

#[test]
fn the_sweep_at_the_start_deletes_only_files_that_no_page_entry_names() {
    let scratch = Scratch::new();
    let mut store = open(&scratch);
    let shown = thread_with_a_page(&scratch, &mut store);
    drop(store);
    let without_entry = kept(&scratch, shown.thread, 99);
    let without_thread = kept(&scratch, ThreadId(77), 1);
    pages::write(scratch.path(), shown.note, HTML).expect("a kept page");
    let unfinished = shown.page.path(scratch.path()).with_extension("tmp");
    std::fs::write(&unfinished, HTML).expect("what a crash leaves");

    let again = open(&scratch);
    flush(&again);

    assert!(exists(&scratch, shown.page));
    assert!(!exists(&scratch, without_entry));
    assert!(!exists(&scratch, without_thread));
    assert!(!exists(&scratch, shown.note));
    assert!(!unfinished.exists());
}
