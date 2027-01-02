use rust_database::{Entity, Layout};
use serde::{Deserialize, Serialize};

use crate::store::conversation::content::{
    Body, StoredDelivery, StoredProgress, StoredSender, StoredSpeaker, StoredStep, StoredToolKind,
};
use crate::store::conversation::{content, entities};

#[derive(Entity, Serialize, Deserialize)]
#[entity(name = "entries")]
pub struct StoredEntry {
    pub thread: u64,
    pub position: u64,
    pub harness: String,
    pub content: StoredContent,
}

#[derive(Layout, Serialize, Deserialize)]
pub enum StoredContent {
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
        body: Body,
        thread: Option<u64>,
    },
    Plan(Vec<StoredStep>),
}

impl From<StoredEntry> for entities::StoredEntry {
    fn from(old: StoredEntry) -> Self {
        Self {
            thread: old.thread,
            position: old.position,
            harness: old.harness,
            at: None,
            content: old.content.into(),
        }
    }
}

impl From<StoredContent> for content::StoredContent {
    fn from(old: StoredContent) -> Self {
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
                body,
                thread,
            },
            StoredContent::Plan(steps) => Self::Plan(steps),
        }
    }
}
