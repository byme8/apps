use std::path::PathBuf;

use rust_database::{Database, Entity, Layout};
use serde::{Deserialize, Serialize};

use super::super::support::Scratch;
use super::no_older;
use crate::server::event::FileFate;
use crate::store::conversation::{FILE, Open, read};
use crate::thread::tool_call::run::RunState;
use crate::thread::transcript::Content;

#[derive(Entity, Serialize, Deserialize)]
#[entity(
    name = "entries",
    version = 7,
    upgrade = no_older,
    ascending(by_position = (thread, position))
)]
struct EntryOfVersion7 {
    thread: u64,
    position: u64,
    harness: String,
    content: ContentOfVersion7,
}

#[derive(Layout, Serialize, Deserialize)]
#[allow(dead_code)]
enum ContentOfVersion7 {
    User,
    Said,
    Tool {
        id: String,
        title: String,
        kind: KindOfVersion7,
        progress: ProgressOfVersion7,
        body: BodyOfVersion7,
        thread: Option<u64>,
    },
    Plan,
    Page {
        title: String,
        height: u32,
        source: Option<PathBuf>,
    },
}

#[derive(Layout, Serialize, Deserialize)]
enum KindOfVersion7 {
    Read,
}

#[derive(Layout, Serialize, Deserialize)]
#[allow(dead_code)]
enum ProgressOfVersion7 {
    Unfinished,
    Done,
}

#[derive(Layout, Serialize, Deserialize)]
enum BodyOfVersion7 {
    Inline(PartsOfVersion7),
    Pieces { generation: u32 },
}

#[derive(Layout, Serialize, Deserialize)]
struct PartsOfVersion7 {
    content: Vec<PartOfVersion7>,
    paths: Vec<PathBuf>,
    input: Vec<String>,
}

#[derive(Layout, Serialize, Deserialize)]
#[allow(dead_code, clippy::large_enum_variant)]
enum PartOfVersion7 {
    Text(String),
    Diff,
    Other(String),
    Run(RunOfVersion7),
}

#[derive(Layout, Serialize, Deserialize)]
#[allow(dead_code)]
enum StateOfVersion7 {
    Asked,
    Running,
    Ok,
}

#[derive(Layout, Serialize, Deserialize)]
struct RunOfVersion7 {
    id: Option<String>,
    name: String,
    script: Option<String>,
    state: StateOfVersion7,
    started: Option<u64>,
    ms: Option<u64>,
    progress: Option<u64>,
    result: Option<String>,
    error: Option<String>,
    items: Vec<String>,
    left_out: u64,
    changes: Option<ChangesOfVersion7>,
}

#[derive(Layout, Serialize, Deserialize)]
struct ChangesOfVersion7 {
    files: Vec<FileOfVersion7>,
    left_out: u64,
    problem: Option<String>,
}

#[derive(Layout, Serialize, Deserialize)]
struct FileOfVersion7 {
    path: PathBuf,
    what: FateOfVersion7,
    diff: Option<DiffOfVersion7>,
}

#[derive(Layout, Serialize, Deserialize)]
enum FateOfVersion7 {
    Changed,
    Made,
}

#[derive(Layout, Serialize, Deserialize)]
struct DiffOfVersion7 {
    path: PathBuf,
    old: Option<String>,
    new: String,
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

fn parts() -> PartsOfVersion7 {
    let diff = DiffOfVersion7 {
        path: PathBuf::from("/work/made.rs"),
        old: None,
        new: "fn a() {}".to_string(),
    };
    let files = vec![
        FileOfVersion7 {
            path: PathBuf::from("/work/made.rs"),
            what: FateOfVersion7::Made,
            diff: Some(diff),
        },
        FileOfVersion7 {
            path: PathBuf::from("/work/large.rs"),
            what: FateOfVersion7::Changed,
            diff: None,
        },
    ];
    let run = RunOfVersion7 {
        id: Some("run-1".to_string()),
        name: "Build".to_string(),
        script: Some("await sh('make')".to_string()),
        state: StateOfVersion7::Ok,
        started: Some(5),
        ms: Some(9),
        progress: None,
        result: Some("built".to_string()),
        error: None,
        items: Vec::new(),
        left_out: 2,
        changes: Some(ChangesOfVersion7 {
            files,
            left_out: 3,
            problem: Some("late".to_string()),
        }),
    };
    PartsOfVersion7 {
        content: vec![
            PartOfVersion7::Run(run),
            PartOfVersion7::Text("done".to_string()),
        ],
        paths: vec![PathBuf::from("/work/a/file")],
        input: Vec::new(),
    }
}

fn worker(position: u64, body: BodyOfVersion7) -> EntryOfVersion7 {
    EntryOfVersion7 {
        thread: 1,
        position,
        harness: "claude".to_string(),
        content: ContentOfVersion7::Tool {
            id: format!("tool-{position}"),
            title: "Build".to_string(),
            kind: KindOfVersion7::Read,
            progress: ProgressOfVersion7::Done,
            body,
            thread: Some(4),
        },
    }
}

#[test]
fn the_changed_files_of_a_run_of_version_7_open_as_version_8() {
    // TEST_POINT: runs kept before a file could be withheld stay readable, short ones and long ones
    let scratch = Scratch::new();
    let database = Database::builder()
        .collection::<EntryOfVersion7>()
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
            let mut entries = tx.collection::<EntryOfVersion7>()?;
            entries.insert(1, 1, &worker(1, BodyOfVersion7::Inline(parts())))?;
            entries.insert(2, 1, &worker(2, BodyOfVersion7::Pieces { generation: 3 }))?;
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
        let run = tool.run.as_ref().expect("a run");
        assert_eq!((run.name.as_str(), run.state), ("Build", RunState::Ok));
        assert_eq!((run.ms, run.left_out), (Some(9), 2));
        let changes = run.changes.as_ref().expect("its changes");
        assert_eq!(changes.left_out, 3);
        assert_eq!(changes.problem.as_deref(), Some("late"));
        let [made, large] = &changes.files[..] else {
            panic!("{} files", changes.files.len());
        };
        assert_eq!((made.what, large.what), (FileFate::Made, FileFate::Changed));
        assert_eq!(made.diff.as_ref().expect("its diff").new, "fn a() {}");
        assert_eq!(large.path, PathBuf::from("/work/large.rs"));
        assert_eq!(large.diff, None);
        assert_eq!((&made.withheld, &large.withheld), (&None, &None));
    }
}
