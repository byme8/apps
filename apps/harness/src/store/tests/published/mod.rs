mod app_v5;
mod before_board;
mod conversation;
pub mod last;
mod layouts;
mod list;
mod sessions_v2;
mod sessions_v3;
mod texts;
mod version_4;
mod version_5;
mod version_6;
mod version_7;
mod version_8;
mod without_levels;
mod worker_run;

use std::path::{Path, PathBuf};

use rust_database::Database;

use super::support::{Scratch, open};
use crate::store::conversation::{FILE, Open, read, read_offer};
use crate::store::list::entities::{APP, GROUP};
use crate::store::record::GroupId;
use crate::thread::ThreadId;
use crate::thread::tool_call::Progress;
use crate::thread::transcript::{Content, Speaker};

const FOLDER: &str = "/work/a";
const AGENT: &str = "claude";

fn no_older<T>(version: u32, _: &[u8]) -> rust_database::Result<T> {
    Err(format!("version {version}").into())
}

fn published() -> Scratch {
    let scratch = Scratch::new();
    let database = Database::builder()
        .collection::<list::App>()
        .collection::<list::Group>()
        .collection::<list::Thread>()
        .collection::<conversation::Entry>()
        .collection::<conversation::Offer>()
        .open_or_migrate(scratch.file(FILE), |_| {})
        .expect("a database of the published build");
    database
        .transaction(|tx| {
            tx.collection::<list::App>()?
                .insert(APP, GROUP, &list::app())?;
            tx.collection::<list::Group>()?
                .insert(7, GROUP, &list::group())?;
            let exporter = list::thread("Exporter", Some(7));
            let columns = list::thread("Columns", None);
            tx.collection::<list::Thread>()?
                .insert(3, GROUP, &exporter)?;
            tx.collection::<list::Thread>()?
                .insert(4, GROUP, &columns)?;
            for (id, entry) in (1..).zip(conversation::entries(3)) {
                tx.collection::<conversation::Entry>()?
                    .insert(id, 3, &entry)?;
            }
            tx.collection::<conversation::Offer>()?
                .insert(1, GROUP, &conversation::offer())
        })
        .expect("its records");
    scratch
}

#[test]
fn the_list_of_the_published_build_opens_with_every_field() {
    // TEST_POINT: an update of Harness must not lose threads, groups, settings or unsent text
    let scratch = published();
    let store = open(&scratch);
    let saved = store.saved();

    assert!(store.is_saving());
    assert_eq!(saved.next, 9);
    assert_eq!(saved.open, Some(ThreadId(3)));
    assert_eq!(saved.last_harness.as_deref(), Some(AGENT));
    assert_eq!(saved.sidebar_width, Some(300.0));
    assert_eq!(saved.send_mode.len(), 1);
    assert_eq!(saved.collapsed_folders, [PathBuf::from("/work/closed")]);
    assert_eq!(saved.folders, [PathBuf::from("/work/added")]);
    assert_eq!(saved.folder_filter, [PathBuf::from(FOLDER)]);
    assert!(saved.hides_details);
    let [group] = &saved.groups[..] else {
        panic!("{} groups", saved.groups.len());
    };
    assert_eq!((group.id, group.name.as_str()), (GroupId(7), "Release"));
    assert!(group.collapsed && group.notes.is_empty());
    assert_eq!(saved.threads.len(), 2);
    let thread = store.thread(ThreadId(3)).expect("the thread");
    assert_eq!(thread.title.as_deref(), Some("Exporter"));
    assert_eq!(thread.folder, Path::new(FOLDER));
    assert_eq!(thread.group, Some(GroupId(7)));
    assert_eq!((thread.created, thread.used), (11, 12));
    assert!(thread.started && thread.settled && thread.unseen);
    assert!(!thread.aside && !thread.halted && thread.parent.is_none());
    assert_eq!(thread.unsent.text, "half a thought");
    assert_eq!(thread.unsent.queue.len(), 1);
    assert_eq!(thread.unsent.queue[0].from, None);
    assert!(!thread.picks.is_empty());
}

#[test]
fn the_conversation_and_offer_of_the_published_build_open_unchanged() {
    // TEST_POINT: what was said before senders and links to threads existed stays readable
    let scratch = published();
    let database = Open::at(scratch.path()).expect("the database");
    let view = database.view().expect("a view");

    let kept = read(&view, 3).expect("the conversation");

    let [said, context, tool] = &kept.entries[..] else {
        panic!("{} entries", kept.entries.len());
    };
    let (Content::Text(said), Content::Text(context)) = (&said.content, &context.content) else {
        panic!("no texts");
    };
    assert_eq!(said.uuid.as_deref(), Some("message-1"));
    assert!(said.is_steered && said.from.is_none());
    assert_eq!(context.speaker, Speaker::Context);
    let Content::Tool(tool) = &tool.content else {
        panic!("no tool call");
    };
    assert_eq!((tool.id.as_str(), &*tool.title), ("tool-1", "Edit it"));
    assert_eq!(tool.progress(), Progress::Done);
    let offer = read_offer(&view, AGENT, FOLDER).expect("a readable offer");
    let offer = offer.expect("the offer").offer;
    assert_eq!(offer.commands[0].name, "review");
    let value = &offer.options[0].groups[0].values[0];
    assert_eq!((value.value.as_str(), &value.efforts), ("plan", &None));
}
