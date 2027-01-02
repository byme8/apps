use std::path::PathBuf;

use serde::Deserialize;

use crate::store::conversation::content::{
    StoredDelivery, StoredDiff, StoredInput, StoredProgress, StoredSender, StoredSpeaker,
    StoredStep, StoredToolKind,
};
use crate::store::conversation::convert::into_each;
use crate::store::conversation::worker_run::{StoredRunItem, StoredRunProgress, StoredWorkerState};
use crate::store::conversation::{content, entities, worker_run};

#[derive(Deserialize)]
pub struct StoredEntry<Run> {
    pub thread: u64,
    pub position: u64,
    pub harness: String,
    pub content: StoredContent<Run>,
}

#[derive(Deserialize)]
pub enum StoredContent<Run> {
    User {
        delivery: StoredDelivery,
        message: Option<String>,
        is_steered: bool,
        from: Option<StoredSender>,
    },
    Said {
        by: StoredSpeaker,
        message_id: Option<String>,
    },
    Tool {
        id: String,
        title: String,
        kind: StoredToolKind,
        progress: StoredProgress,
        body: Body<Run>,
        thread: Option<u64>,
    },
    Plan(Vec<StoredStep>),
    Page {
        title: String,
        height: u32,
        source: Option<PathBuf>,
    },
}

#[derive(Deserialize)]
pub enum Body<Run> {
    Inline(StoredToolBody<Run>),
    Pieces { generation: u32 },
}

#[derive(Deserialize)]
pub struct StoredToolBody<Run> {
    pub content: Vec<StoredToolContent<Run>>,
    pub paths: Vec<PathBuf>,
    pub input: Vec<StoredInput>,
}

#[derive(Deserialize)]
pub enum StoredToolContent<Run> {
    Text(String),
    Diff(StoredDiff),
    Other(String),
    Run(Run),
}

#[derive(Deserialize)]
pub struct StoredWorkerRun {
    pub id: Option<String>,
    pub name: String,
    pub script: Option<String>,
    pub state: StoredWorkerState,
    pub started: Option<u64>,
    pub ms: Option<u64>,
    pub progress: Option<StoredRunProgress>,
    pub result: Option<String>,
    pub error: Option<String>,
    pub items: Vec<StoredRunItem>,
    pub left_out: u64,
}

impl<Run: Into<worker_run::StoredWorkerRun>> From<StoredEntry<Run>> for entities::StoredEntry {
    fn from(old: StoredEntry<Run>) -> Self {
        Self {
            thread: old.thread,
            position: old.position,
            harness: old.harness,
            at: None,
            content: old.content.into(),
        }
    }
}

impl<Run: Into<worker_run::StoredWorkerRun>> From<StoredContent<Run>> for content::StoredContent {
    fn from(old: StoredContent<Run>) -> Self {
        match old {
            StoredContent::User {
                delivery,
                message,
                is_steered,
                from,
            } => Self::User {
                delivery,
                message,
                is_steered,
                from,
                how: None,
            },
            StoredContent::Said { by, message_id } => Self::Said { by, message_id },
            StoredContent::Tool {
                id,
                title,
                kind,
                progress,
                body,
                thread,
            } => Self::Tool {
                id,
                title,
                kind,
                progress,
                body: body.into(),
                thread,
            },
            StoredContent::Plan(steps) => Self::Plan(steps),
            StoredContent::Page {
                title,
                height,
                source,
            } => Self::Page {
                title,
                height,
                source,
            },
        }
    }
}

impl<Run: Into<worker_run::StoredWorkerRun>> From<Body<Run>> for content::Body {
    fn from(old: Body<Run>) -> Self {
        match old {
            Body::Inline(body) => Self::Inline(content::StoredToolBody {
                content: into_each(body.content),
                paths: body.paths,
                input: body.input,
            }),
            Body::Pieces { generation } => Self::Pieces { generation },
        }
    }
}

impl<Run: Into<worker_run::StoredWorkerRun>> From<StoredToolContent<Run>>
    for content::StoredToolContent
{
    fn from(old: StoredToolContent<Run>) -> Self {
        match old {
            StoredToolContent::Text(text) => Self::Text(text),
            StoredToolContent::Diff(diff) => Self::Diff(diff),
            StoredToolContent::Other(what) => Self::Other(what),
            StoredToolContent::Run(run) => Self::Run(run.into()),
        }
    }
}

impl From<StoredWorkerRun> for worker_run::StoredWorkerRun {
    fn from(old: StoredWorkerRun) -> Self {
        Self {
            id: old.id,
            name: old.name,
            script: old.script,
            state: old.state,
            started: old.started,
            ms: old.ms,
            progress: old.progress,
            result: old.result,
            error: old.error,
            items: old.items,
            left_out: old.left_out,
            changes: None,
        }
    }
}
