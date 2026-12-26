use std::path::PathBuf;

use rust_database::{Entity, Layout};
use serde::{Deserialize, Serialize};

use super::{AGENT, FOLDER, no_older};

#[derive(Entity, Serialize, Deserialize)]
#[entity(name = "entries", version = 2, upgrade = no_older, ascending(by_position = (thread, position)))]
pub struct Entry {
    thread: u64,
    position: u64,
    harness: String,
    content: EntryContent,
}

#[derive(Layout, Serialize, Deserialize)]
enum EntryContent {
    User {
        delivery: Delivery,
        message: Option<String>,
        is_steered: bool,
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
    },
}

#[derive(Layout, Serialize, Deserialize)]
enum Delivery {
    Waiting,
    Steered,
    Delivered,
}

#[derive(Layout, Serialize, Deserialize)]
enum SaidBy {
    Agent,
    Thought,
    Note,
    Break,
    Context,
}

#[derive(Layout, Serialize, Deserialize)]
enum ToolKind {
    Read,
    Edit,
}

#[derive(Layout, Serialize, Deserialize)]
enum ToolProgress {
    Unfinished,
    Done,
}

#[derive(Layout, Serialize, Deserialize)]
enum ToolBody {
    Inline {
        content: Vec<ToolContent>,
        paths: Vec<PathBuf>,
        input: Vec<String>,
    },
}

#[derive(Layout, Serialize, Deserialize)]
enum ToolContent {
    Text(String),
}

#[derive(Entity, Serialize, Deserialize)]
#[entity(
    name = "offers",
    unique(of_folder = (harness, folder)),
    descending(newest = (harness, at))
)]
pub struct Offer {
    harness: String,
    folder: String,
    at: u64,
    options: Vec<OfferedOption>,
    commands: Vec<OfferedCommand>,
}

#[derive(Layout, Serialize, Deserialize)]
struct OfferedOption {
    id: String,
    name: String,
    description: Option<String>,
    groups: Vec<OfferedGroup>,
}

#[derive(Layout, Serialize, Deserialize)]
struct OfferedGroup {
    name: Option<String>,
    values: Vec<OfferedValue>,
}

#[derive(Layout, Serialize, Deserialize)]
struct OfferedValue {
    value: String,
    name: String,
    description: Option<String>,
}

#[derive(Layout, Serialize, Deserialize)]
struct OfferedCommand {
    name: String,
    description: String,
    hint: Option<String>,
}

pub fn entries(thread: u64) -> impl Iterator<Item = Entry> {
    let contents = [
        EntryContent::User {
            delivery: Delivery::Delivered,
            message: Some("message-1".to_string()),
            is_steered: true,
        },
        EntryContent::Said {
            by: SaidBy::Context,
            message_id: None,
        },
        EntryContent::Tool {
            id: "tool-1".to_string(),
            title: "Edit it".to_string(),
            kind: ToolKind::Edit,
            progress: ToolProgress::Done,
            body: ToolBody::Inline {
                content: vec![ToolContent::Text("the output".to_string())],
                paths: vec![PathBuf::from("/work/a/file")],
                input: Vec::new(),
            },
        },
    ];
    (1..).zip(contents).map(move |(position, content)| Entry {
        thread,
        position,
        harness: AGENT.to_string(),
        content,
    })
}

pub fn offer() -> Offer {
    let value = OfferedValue {
        value: "plan".to_string(),
        name: "Plan".to_string(),
        description: Some("Only plans".to_string()),
    };
    let option = OfferedOption {
        id: "mode".to_string(),
        name: "Mode".to_string(),
        description: None,
        groups: vec![OfferedGroup {
            name: None,
            values: vec![value],
        }],
    };
    Offer {
        harness: AGENT.to_string(),
        folder: FOLDER.to_string(),
        at: 5,
        options: vec![option],
        commands: vec![OfferedCommand {
            name: "review".to_string(),
            description: "Reviews".to_string(),
            hint: None,
        }],
    }
}
