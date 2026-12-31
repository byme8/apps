use std::path::PathBuf;

use rust_database::{Database, Entity, Layout};
use serde::{Deserialize, Serialize};

use super::super::support::Scratch;
use super::no_older;
use crate::store::conversation::{FILE, Open, read};
use crate::thread::tool_call::run::RunState;
use crate::thread::transcript::Content;

#[derive(Entity, Serialize, Deserialize)]
#[entity(
    name = "entries",
    version = 6,
    upgrade = no_older,
    ascending(by_position = (thread, position))
)]
struct EntryOfVersion6 {
    thread: u64,
    position: u64,
    harness: String,
    content: ContentOfVersion6,
}

#[derive(Layout, Serialize, Deserialize)]
#[allow(dead_code)]
enum ContentOfVersion6 {
    User,
    Said,
    Tool {
        id: String,
        title: String,
        kind: KindOfVersion6,
        progress: ProgressOfVersion6,
        body: BodyOfVersion6,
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
enum KindOfVersion6 {
    Read,
}

#[derive(Layout, Serialize, Deserialize)]
#[allow(dead_code)]
enum ProgressOfVersion6 {
    Unfinished,
    Done,
}

#[derive(Layout, Serialize, Deserialize)]
enum BodyOfVersion6 {
    Inline(PartsOfVersion6),
}

#[derive(Layout, Serialize, Deserialize)]
struct PartsOfVersion6 {
    content: Vec<PartOfVersion6>,
    paths: Vec<PathBuf>,
    input: Vec<String>,
}

#[derive(Layout, Serialize, Deserialize)]
#[allow(dead_code)]
enum PartOfVersion6 {
    Text(String),
    Diff,
    Other(String),
    Run(RunOfVersion6),
}

#[derive(Layout, Serialize, Deserialize)]
#[allow(dead_code)]
enum StateOfVersion6 {
    Asked,
    Running,
    Ok,
}

#[derive(Layout, Serialize, Deserialize)]
struct RunOfVersion6 {
    id: Option<String>,
    name: String,
    script: Option<String>,
    state: StateOfVersion6,
    started: Option<u64>,
    ms: Option<u64>,
    progress: Option<u64>,
    result: Option<String>,
    error: Option<String>,
    items: Vec<String>,
    left_out: u64,
}

fn worker() -> ContentOfVersion6 {
    let run = RunOfVersion6 {
        id: Some("run-1".to_string()),
        name: "Build".to_string(),
        script: Some("await sh('make')".to_string()),
        state: StateOfVersion6::Ok,
        started: Some(5),
        ms: Some(9),
        progress: None,
        result: Some("built".to_string()),
        error: None,
        items: Vec::new(),
        left_out: 2,
    };
    ContentOfVersion6::Tool {
        id: "tool-1".to_string(),
        title: "Build".to_string(),
        kind: KindOfVersion6::Read,
        progress: ProgressOfVersion6::Done,
        body: BodyOfVersion6::Inline(PartsOfVersion6 {
            content: vec![
                PartOfVersion6::Run(run),
                PartOfVersion6::Text("done".to_string()),
            ],
            paths: vec![PathBuf::from("/work/a/file")],
            input: Vec::new(),
        }),
        thread: Some(4),
    }
}

#[test]
fn a_worker_run_and_a_page_of_version_6_open_as_version_7() {
    // TEST_POINT: runs kept before their changed files were recorded must not close the whole database
    let scratch = Scratch::new();
    let database = Database::builder()
        .collection::<EntryOfVersion6>()
        .open_or_migrate(scratch.file(FILE), |_| {})
        .expect("a database of an earlier version");
    let page = ContentOfVersion6::Page {
        title: "Report".to_string(),
        height: 300,
        source: None,
    };
    database
        .transaction(|tx| {
            let mut entries = tx.collection::<EntryOfVersion6>()?;
            for (position, content) in (1..).zip([worker(), page]) {
                let entry = EntryOfVersion6 {
                    thread: 1,
                    position,
                    harness: "claude".to_string(),
                    content,
                };
                entries.insert(position, 1, &entry)?;
            }
            Ok(())
        })
        .expect("its records");
    drop(database);

    let database = Open::at(scratch.path()).expect("the database");
    let view = database.view().expect("a view");
    let kept = read(&view, 1).expect("the conversation");

    let [worker, page] = &kept.entries[..] else {
        panic!("{} entries", kept.entries.len());
    };
    let Content::Tool(tool) = &worker.content else {
        panic!("no tool call");
    };
    let run = tool.run.as_ref().expect("a run");
    assert_eq!(run.name, "Build");
    assert_eq!(run.script.as_deref(), Some("await sh('make')"));
    assert_eq!(run.state, RunState::Ok);
    assert_eq!((run.started, run.ms), (Some(5), Some(9)));
    assert_eq!(run.result.as_deref(), Some("built"));
    assert_eq!(run.left_out, 2);
    assert_eq!(run.changes, None);
    assert_eq!(tool.content.len(), 1);
    assert_eq!(tool.paths, [PathBuf::from("/work/a/file")]);
    assert!(matches!(page.content, Content::Page(_)));
}
