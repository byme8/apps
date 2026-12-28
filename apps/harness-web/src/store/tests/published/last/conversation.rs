use std::path::PathBuf;

use rust_database::{Entity, Layout};
use serde::{Deserialize, Serialize};

use super::super::{AGENT, no_older};

#[derive(Entity, Serialize, Deserialize)]
#[entity(name = "entries", version = 3, upgrade = no_older, ascending(by_position = (thread, position)))]
pub struct Entry {
    thread: u64,
    position: u64,
    harness: String,
    content: EntryContent,
}

#[derive(Layout, Serialize, Deserialize)]
pub enum EntryContent {
    User {
        delivery: Delivery,
        message: Option<String>,
        is_steered: bool,
        from: Option<Sender>,
    },
    Said {
        by: SaidBy,
        message_id: Option<String>,
    },
    Tool {
        id: String,
        title: String,
        kind: ToolKind,
        progress: ToolProgress,
        body: ToolBody,
        thread: Option<u64>,
    },
    Plan(Vec<Step>),
}

#[derive(Layout, Serialize, Deserialize)]
pub struct Sender {
    thread: u64,
    title: String,
}

impl Sender {
    pub fn of(thread: u64, title: &str) -> Self {
        Self {
            thread,
            title: title.to_string(),
        }
    }
}

#[derive(Layout, Serialize, Deserialize)]
#[allow(dead_code)]
pub enum Delivery {
    Waiting,
    Steered,
    Delivered,
}

#[derive(Layout, Serialize, Deserialize)]
#[allow(dead_code)]
pub enum SaidBy {
    Agent,
    Thought,
    Note,
    Break,
    Context,
    Notes,
}

#[derive(Layout, Serialize, Deserialize)]
#[allow(dead_code)]
pub enum ToolKind {
    Read,
    Edit,
    Delete,
    Move,
    Search,
    Execute,
    Think,
    Fetch,
    SwitchMode,
    Question,
    Other,
    LookUp,
    Thread,
}

#[derive(Layout, Serialize, Deserialize)]
#[allow(dead_code)]
pub enum ToolProgress {
    Unfinished,
    Done,
    Declined,
    Rejected,
    Withdrawn,
    Failed,
    Cancelled,
}

#[derive(Layout, Serialize, Deserialize)]
#[allow(dead_code)]
pub enum ToolBody {
    Inline(ToolParts),
    Pieces { generation: u32 },
}

#[derive(Layout, Serialize, Deserialize)]
pub struct ToolParts {
    content: Vec<ToolContent>,
    paths: Vec<PathBuf>,
    input: Vec<Input>,
}

#[derive(Layout, Serialize, Deserialize)]
#[allow(dead_code)]
pub enum ToolContent {
    Text(String),
    Diff(Diff),
    Other(String),
}

#[derive(Layout, Serialize, Deserialize)]
pub struct Diff {
    path: PathBuf,
    old: Option<String>,
    new: String,
}

#[derive(Layout, Serialize, Deserialize)]
#[allow(dead_code)]
pub enum Input {
    Command(String),
    Fields(String),
}

#[derive(Layout, Serialize, Deserialize)]
pub struct Step {
    text: String,
    progress: StepProgress,
}

#[derive(Layout, Serialize, Deserialize)]
#[allow(dead_code)]
pub enum StepProgress {
    Pending,
    InProgress,
    Completed,
}

pub fn said(by: SaidBy) -> EntryContent {
    EntryContent::Said {
        by,
        message_id: None,
    }
}

fn change() -> EntryContent {
    let path = PathBuf::from("/work/a/file");
    EntryContent::Tool {
        id: "tool-1".to_string(),
        title: "Edit it".to_string(),
        kind: ToolKind::Edit,
        progress: ToolProgress::Rejected,
        body: ToolBody::Inline(ToolParts {
            content: vec![ToolContent::Diff(Diff {
                path: path.clone(),
                old: Some("before".to_string()),
                new: "after".to_string(),
            })],
            paths: vec![path],
            input: vec![Input::Command("make".to_string())],
        }),
        thread: Some(4),
    }
}

pub fn entries(thread: u64) -> impl Iterator<Item = Entry> {
    let contents = [
        EntryContent::User {
            delivery: Delivery::Delivered,
            message: Some("message-1".to_string()),
            is_steered: true,
            from: Some(Sender::of(4, "Columns")),
        },
        said(SaidBy::Thought),
        said(SaidBy::Agent),
        change(),
        EntryContent::Plan(vec![Step {
            text: "Export it".to_string(),
            progress: StepProgress::InProgress,
        }]),
        said(SaidBy::Context),
        said(SaidBy::Notes),
    ];
    (1..).zip(contents).map(move |(position, content)| Entry {
        thread,
        position,
        harness: AGENT.to_string(),
        content,
    })
}
