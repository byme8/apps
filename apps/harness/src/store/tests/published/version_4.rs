use rust_database::{Database, Entity, Layout};
use serde::{Deserialize, Serialize};

use super::super::support::Scratch;
use super::no_older;
use crate::store::conversation::{FILE, Open, read};
use crate::thread::transcript::{Content, Speaker};

#[derive(Entity, Serialize, Deserialize)]
#[entity(
    name = "entries",
    version = 4,
    upgrade = no_older,
    ascending(by_position = (thread, position))
)]
struct EntryOfVersion4 {
    thread: u64,
    position: u64,
    harness: String,
    content: ContentOfVersion4,
}

#[derive(Layout, Serialize, Deserialize)]
#[allow(dead_code)]
enum ContentOfVersion4 {
    User,
    Said {
        by: SpeakerOfVersion4,
        message_id: Option<String>,
    },
    Tool,
    Plan,
    Page {
        title: String,
        height: u32,
        source: Option<String>,
    },
}

#[derive(Layout, Serialize, Deserialize)]
#[allow(dead_code)]
enum SpeakerOfVersion4 {
    Agent,
    Thought,
    Note,
    Break,
    Context,
    Notes,
}

#[test]
fn entries_of_version_4_open_as_version_5_with_every_field() {
    // TEST_POINT: conversations written before a fork had a line of its own stay readable
    let scratch = Scratch::new();
    let contents = [
        ContentOfVersion4::Said {
            by: SpeakerOfVersion4::Notes,
            message_id: Some("message-1".to_string()),
        },
        ContentOfVersion4::Page {
            title: "Chart".to_string(),
            height: 100,
            source: Some("/work/a/chart.html".to_string()),
        },
    ];
    let database = Database::builder()
        .collection::<EntryOfVersion4>()
        .open_or_migrate(scratch.file(FILE), |_| {})
        .expect("a database of an earlier version");
    database
        .transaction(|tx| {
            let mut entries = tx.collection::<EntryOfVersion4>()?;
            (1..).zip(contents).try_for_each(|(position, content)| {
                let entry = EntryOfVersion4 {
                    thread: 1,
                    position,
                    harness: "claude".to_string(),
                    content,
                };
                entries.insert(position, 1, &entry)
            })
        })
        .expect("its records");
    drop(database);

    let database = Open::at(scratch.path()).expect("the database");
    let view = database.view().expect("a view");
    let kept = read(&view, 1).expect("the conversation");

    let [said, page] = &kept.entries[..] else {
        panic!("{} entries", kept.entries.len());
    };
    let (Content::Text(said), Content::Page(page)) = (&said.content, &page.content) else {
        panic!("no text and page");
    };
    assert_eq!(said.speaker, Speaker::Notes);
    assert_eq!(said.message_id.as_deref(), Some("message-1"));
    assert_eq!((page.title.as_str(), page.height), ("Chart", 100));
    let source = page.source.as_ref().and_then(|path| path.to_str());
    assert_eq!(source, Some("/work/a/chart.html"));
}
