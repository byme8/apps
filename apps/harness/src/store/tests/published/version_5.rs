use std::path::{Path, PathBuf};

use rust_database::{Database, Entity, Layout};
use serde::{Deserialize, Serialize};

use super::super::support::Scratch;
use super::no_older;
use crate::server::event::ToolContent;
use crate::store::conversation::{FILE, Open, read};
use crate::thread::tool_call::Progress;
use crate::thread::transcript::Content;

#[derive(Entity, Serialize, Deserialize)]
#[entity(
    name = "entries",
    version = 5,
    upgrade = no_older,
    ascending(by_position = (thread, position))
)]
struct EntryOfVersion5 {
    thread: u64,
    position: u64,
    harness: String,
    content: ContentOfVersion5,
}

#[derive(Layout, Serialize, Deserialize)]
#[allow(dead_code)]
enum ContentOfVersion5 {
    User,
    Said,
    Tool {
        id: String,
        title: String,
        kind: KindOfVersion5,
        progress: ProgressOfVersion5,
        body: BodyOfVersion5,
        thread: Option<u64>,
    },
    Plan,
    Page,
}

#[derive(Layout, Serialize, Deserialize)]
#[allow(dead_code)]
enum KindOfVersion5 {
    Read,
    Edit,
}

#[derive(Layout, Serialize, Deserialize)]
#[allow(dead_code)]
enum ProgressOfVersion5 {
    Unfinished,
    Done,
}

#[derive(Layout, Serialize, Deserialize)]
enum BodyOfVersion5 {
    Inline(PartsOfVersion5),
    Pieces { generation: u32 },
}

#[derive(Layout, Serialize, Deserialize)]
struct PartsOfVersion5 {
    content: Vec<PartOfVersion5>,
    paths: Vec<PathBuf>,
    input: Vec<InputOfVersion5>,
}

#[derive(Layout, Serialize, Deserialize)]
#[allow(dead_code)]
enum PartOfVersion5 {
    Text(String),
    Diff(DiffOfVersion5),
    Other(String),
}

#[derive(Layout, Serialize, Deserialize)]
struct DiffOfVersion5 {
    path: PathBuf,
    old: Option<String>,
    new: String,
}

#[derive(Layout, Serialize, Deserialize)]
#[allow(dead_code)]
enum InputOfVersion5 {
    Command(String),
    Fields(String),
}

#[derive(Entity, Serialize, Deserialize)]
#[entity(name = "pieces", ascending(by_entry = (thread, entry)))]
struct Piece {
    thread: u64,
    entry: u64,
    generation: u32,
    start: u64,
    text: String,
}

fn parts() -> PartsOfVersion5 {
    PartsOfVersion5 {
        content: vec![
            PartOfVersion5::Diff(DiffOfVersion5 {
                path: PathBuf::from("/work/a/file"),
                old: Some("before".to_string()),
                new: "after".to_string(),
            }),
            PartOfVersion5::Text("done".to_string()),
            PartOfVersion5::Other("image".to_string()),
        ],
        paths: vec![PathBuf::from("/work/a/file")],
        input: vec![InputOfVersion5::Command("make".to_string())],
    }
}

fn entry(position: u64, body: BodyOfVersion5) -> EntryOfVersion5 {
    EntryOfVersion5 {
        thread: 1,
        position,
        harness: "claude".to_string(),
        content: ContentOfVersion5::Tool {
            id: format!("tool-{position}"),
            title: "Edit it".to_string(),
            kind: KindOfVersion5::Edit,
            progress: ProgressOfVersion5::Done,
            body,
            thread: Some(4),
        },
    }
}

#[test]
fn tool_calls_of_version_5_open_as_version_6_with_every_field() {
    // TEST_POINT: conversations written before workers were shown stay readable, short calls and long ones
    let scratch = Scratch::new();
    let database = Database::builder()
        .collection::<EntryOfVersion5>()
        .collection::<Piece>()
        .open_or_migrate(scratch.file(FILE), |_| {})
        .expect("a database of an earlier version");
    let piece = Piece {
        thread: 1,
        entry: 2,
        generation: 3,
        start: 0,
        text: serde_json::to_string(&parts()).expect("its text"),
    };
    database
        .transaction(|tx| {
            let mut entries = tx.collection::<EntryOfVersion5>()?;
            entries.insert(1, 1, &entry(1, BodyOfVersion5::Inline(parts())))?;
            entries.insert(2, 1, &entry(2, BodyOfVersion5::Pieces { generation: 3 }))?;
            tx.collection::<Piece>()?.insert(1, 1, &piece)
        })
        .expect("its records");
    drop(database);

    let database = Open::at(scratch.path()).expect("the database");
    let view = database.view().expect("a view");
    let kept = read(&view, 1).expect("the conversation");

    assert_eq!(kept.entries.len(), 2);
    for entry in &kept.entries {
        let Content::Tool(tool) = &entry.content else {
            panic!("no tool call");
        };
        assert_eq!(tool.id, format!("tool-{}", entry.key));
        assert_eq!(tool.progress(), Progress::Done);
        assert_eq!(tool.thread.map(|thread| thread.0), Some(4));
        assert_eq!(tool.command(), Some("make"));
        assert_eq!(tool.main_path(), Some(Path::new("/work/a/file")));
        assert_eq!(tool.content.len(), 3);
        assert_eq!(tool.content[1], ToolContent::Text("done".to_string()));
        assert_eq!(tool.run, None);
    }
}
