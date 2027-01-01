mod beside;
mod conversation;
pub mod list;

use std::fs;
use std::path::Path;

use rust_database::{Database, Entity, Result, Transaction};

use super::super::kept::kept;
use super::super::support::{Scratch, flush, open, png};
use super::{AGENT, FOLDER};
use crate::store::conversation::FILE;
use crate::store::images;
use crate::store::list::entities::{APP, GROUP};
use crate::store::record::GroupId;
use crate::thread::ThreadId;
use crate::thread::sub_agents::SubAgentState;
use crate::thread::tool_call::Progress;
use crate::thread::topics::{Got, Range};
use crate::thread::transcript::{Content, Entry, Speaker};

const THREAD: u64 = 3;

fn put<T: Entity>(
    tx: &mut Transaction<'_>,
    group: u64,
    rows: impl IntoIterator<Item = (u64, T)>,
) -> Result<()> {
    let mut records = tx.collection::<T>()?;
    rows.into_iter()
        .try_for_each(|(id, row)| records.insert(id, group, &row))
}

fn conversations(tx: &mut Transaction<'_>) -> Result<()> {
    put(tx, THREAD, (1..).zip(conversation::entries(THREAD)))?;
    put(tx, THREAD, (1..).zip(beside::pieces(THREAD)))?;
    put(tx, THREAD, [(1, beside::picture(THREAD))])?;
    put(tx, THREAD, [(1, beside::session(THREAD))])?;
    put(tx, THREAD, [(1, beside::topic(THREAD))])?;
    put(tx, THREAD, [(1, beside::part(THREAD))])?;
    put(tx, THREAD, [(1, beside::run(THREAD))])?;
    put(tx, THREAD, [(1, beside::run_piece(THREAD))])
}

pub fn database(folder: &Path) -> Database {
    Database::builder()
        .collection::<list::App>()
        .collection::<list::Group>()
        .collection::<list::Thread>()
        .collection::<conversation::Entry>()
        .collection::<beside::Piece>()
        .collection::<beside::Picture>()
        .collection::<beside::Session>()
        .collection::<beside::Topic>()
        .collection::<beside::Part>()
        .collection::<beside::Run>()
        .collection::<beside::RunPiece>()
        .open_or_migrate(folder.join(FILE), |_| {})
        .expect("a database of the last build without web")
}

pub fn write(folder: &Path) {
    let database = database(folder);
    database
        .transaction(|tx| {
            put(tx, GROUP, [(APP, list::app())])?;
            put(tx, GROUP, [(7, list::group())])?;
            let threads = [
                (THREAD, list::thread("Exporter", None)),
                (4, list::thread("Columns", Some(THREAD))),
            ];
            put(tx, GROUP, threads)?;
            conversations(tx)
        })
        .expect("its records");
    let pictures = images::folder_in(folder);
    fs::create_dir(&pictures).expect("a folder for pictures");
    for name in ["3-1.png", "3-2.png"] {
        fs::write(pictures.join(name), png()).expect("a picture");
    }
}

pub fn grow(folder: &Path, count: u64) {
    let database = database(folder);
    for number in 0..count {
        database
            .transaction(|tx| put(tx, 4, [(100 + number, beside::picture(4))]))
            .expect("one more record");
    }
}

#[test]
fn the_list_of_the_last_build_without_web_opens_with_every_field() {
    // TEST_POINT: R22, the takeover keeps threads, trees, groups with their notes and settings
    let scratch = Scratch::new();
    write(scratch.path());

    let store = open(&scratch);

    assert!(store.is_saving());
    assert_eq!(store.notices(), Vec::<String>::new());
    let saved = store.saved();
    assert_eq!((saved.next, saved.open), (9, Some(ThreadId(4))));
    let mode = saved.default_modes.get(AGENT).map(String::as_str);
    assert_eq!(mode, Some("plan"));
    assert!(saved.hides_details && saved.side_panel_width.is_none());
    assert_eq!(saved.folder_filter, [Path::new(FOLDER)]);
    let [group] = &saved.groups[..] else {
        panic!("{} groups", saved.groups.len());
    };
    assert_eq!((group.id, group.revision), (GroupId(7), 5));
    assert_eq!(group.notes, "Freeze on Friday");
    let by = group.notes_by.as_ref().map(|by| (by.thread, &*by.title));
    assert_eq!(by, Some((ThreadId(THREAD), "Exporter")));
    let thread = store.thread(ThreadId(4)).expect("the thread below");
    assert_eq!(thread.parent, Some(ThreadId(THREAD)));
    assert!(thread.creator.is_some() && thread.has_given_title);
    assert!(thread.folded && thread.halted && thread.unseen);
    let seen = thread.notes_seen.expect("notes it has seen");
    assert_eq!((seen.group, seen.revision), (GroupId(7), 5));
    assert_eq!(thread.unsent.text, "half a thought");
    assert_eq!(thread.unsent.images.len(), 1);
    assert_eq!(thread.unsent.queue.len(), 1);
}

#[test]
fn a_conversation_of_the_last_build_without_web_opens_with_every_field() {
    // TEST_POINT: R22, entries of version 3 and all that stands beside them survive the takeover
    let scratch = Scratch::new();
    write(scratch.path());
    let store = open(&scratch);
    flush(&store);

    let kept = kept(&store, ThreadId(THREAD));

    let [user, thought, agent, tool, plan, context, notes] = &kept.entries[..] else {
        panic!("{} entries", kept.entries.len());
    };
    let said = |entry: &Entry| match &entry.content {
        Content::Text(text) => Some((text.speaker, text.text.clone())),
        _ => None,
    };
    assert_eq!(said(user), Some((Speaker::User, "What is new?".into())));
    assert_eq!(said(thought), Some((Speaker::Thought, "A thought".into())));
    assert_eq!(said(agent), Some((Speaker::Agent, "An answer".into())));
    assert_eq!(
        said(context),
        Some((Speaker::Context, "Sent topics".into()))
    );
    assert_eq!(said(notes), Some((Speaker::Notes, "Sent notes".into())));
    let Content::Text(user) = &user.content else {
        panic!("no message");
    };
    assert_eq!(user.files[0].0, "3-1.png");
    assert_eq!(
        user.from.as_ref().map(|from| from.thread),
        Some(ThreadId(4))
    );
    let Content::Tool(tool) = &tool.content else {
        panic!("no tool call");
    };
    assert_eq!(tool.progress(), Progress::Rejected);
    assert!(matches!(&plan.content, Content::Plan(steps) if steps.len() == 1));
    let session = &kept.sessions[AGENT];
    assert_eq!((session.id.as_str(), session.seen), ("session-1", 6));
    assert_eq!(kept.topics[0].ranges, [Range { from: 1, to: 3 }]);
    assert_eq!(kept.told[&6][0].got, Got::Mention);
    let [run] = &kept.sub_agents[..] else {
        panic!("{} sub-agents", kept.sub_agents.len());
    };
    assert_eq!(run.about.state, SubAgentState::Failed);
    assert_eq!(run.about.context, Some(16_902));
    let [Content::Text(step)] = &run.entries[..] else {
        panic!("{} steps", run.entries.len());
    };
    assert_eq!(step.text, "Found it");
    let pictures = images::folder_in(scratch.path());
    assert!(pictures.join("3-1.png").is_file() && pictures.join("3-2.png").is_file());
}
