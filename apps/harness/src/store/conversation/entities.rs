use rust_database::{Entity, Layout, Result, decode_previous};
use serde::de::DeserializeOwned;
use serde::{Deserialize, Serialize};

use super::content::StoredContent;
use super::older::{
    content_v2, content_v3, content_v6, content_v7, content_v9, sessions_v1, sessions_v2,
    sessions_v3,
};
use super::worker_run::StoredWorkerRun;

fn entry_with<Run>(body: &[u8]) -> Result<StoredEntry>
where
    Run: DeserializeOwned + Into<StoredWorkerRun>,
{
    decode_previous::<content_v6::StoredEntry<Run>>(body).map(Into::into)
}

fn upgrade(version: u32, body: &[u8]) -> Result<StoredEntry> {
    match version {
        1 | 2 => decode_previous::<content_v2::StoredEntry>(body).map(Into::into),
        3 => decode_previous::<content_v3::StoredEntry>(body).map(Into::into),
        4..=6 => entry_with::<content_v6::StoredWorkerRun>(body),
        7 => entry_with::<content_v7::StoredWorkerRun>(body),
        8 => entry_with::<StoredWorkerRun>(body),
        9 => decode_previous::<content_v9::StoredEntry>(body).map(Into::into),
        other => Err(format!("an entry has the unknown version {other}").into()),
    }
}

#[derive(Entity, Serialize, Deserialize, Clone, Debug, PartialEq)]
#[entity(name = "entries", version = 10, upgrade = upgrade, ascending(by_position = (thread, position)))]
pub struct StoredEntry {
    pub thread: u64,
    pub position: u64,
    pub harness: String,
    pub at: Option<u64>,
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
        2 => decode_previous::<sessions_v2::StoredSession>(body).map(Into::into),
        3 => decode_previous::<sessions_v3::StoredSession>(body).map(Into::into),
        other => Err(format!("a session has the unknown version {other}").into()),
    }
}

#[derive(Entity, Serialize, Deserialize, Clone, Debug, PartialEq)]
#[entity(
    name = "sessions",
    version = 4,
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
    pub has_symbols: bool,
    pub promised: Vec<StoredPromise>,
}

#[derive(Layout, Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct StoredPromise {
    pub id: String,
    pub name: String,
    pub told_with: Option<String>,
}
