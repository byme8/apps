use rust_database::{Entity, Result, decode_previous};
use serde::{Deserialize, Serialize};

use super::content::StoredContent;
use super::older::{content_v2, content_v3, sessions_v1};

fn upgrade(version: u32, body: &[u8]) -> Result<StoredEntry> {
    match version {
        1 | 2 => decode_previous::<content_v2::StoredEntry>(body).map(Into::into),
        3 => decode_previous::<content_v3::StoredEntry>(body).map(Into::into),
        4 => decode_previous(body),
        other => Err(format!("an entry has the unknown version {other}").into()),
    }
}

#[derive(Entity, Serialize, Deserialize, Clone, Debug, PartialEq)]
#[entity(name = "entries", version = 5, upgrade = upgrade, ascending(by_position = (thread, position)))]
pub struct StoredEntry {
    pub thread: u64,
    pub position: u64,
    pub harness: String,
    pub content: StoredContent,
}

#[derive(Entity, Serialize, Deserialize, Clone, Debug, PartialEq)]
#[entity(name = "pieces", ascending(by_entry = (thread, entry)))]
pub struct Piece {
    pub thread: u64,
    pub entry: u64,
    pub generation: u32,
    pub start: u64,
    pub text: String,
}

#[derive(Entity, Serialize, Deserialize, Clone, Debug, PartialEq)]
#[entity(name = "pictures", ascending(by_entry = (thread, entry)))]
pub struct SentPicture {
    pub thread: u64,
    pub entry: u64,
    pub number: u32,
    #[index]
    pub file: String,
}

fn upgrade_session(version: u32, body: &[u8]) -> Result<StoredSession> {
    match version {
        1 => decode_previous::<sessions_v1::StoredSession>(body).map(Into::into),
        other => Err(format!("a session has the unknown version {other}").into()),
    }
}

#[derive(Entity, Serialize, Deserialize, Clone, Debug, PartialEq)]
#[entity(
    name = "sessions",
    version = 2,
    upgrade = upgrade_session,
    unique(of_harness = (thread, harness))
)]
pub struct StoredSession {
    pub thread: u64,
    pub harness: String,
    pub session: String,
    pub mark: Option<String>,
    pub sent: Vec<String>,
    pub seen: u64,
    pub is_to_fork: bool,
}
