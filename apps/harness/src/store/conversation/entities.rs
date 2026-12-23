use rust_database::Entity;
use serde::{Deserialize, Serialize};

use super::content::StoredContent;

#[derive(Entity, Serialize, Deserialize, Clone, Debug, PartialEq)]
#[entity(name = "entries", ascending(by_position = (thread, position)))]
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

#[derive(Entity, Serialize, Deserialize, Clone, Debug, PartialEq)]
#[entity(name = "sessions", unique(of_harness = (thread, harness)))]
pub struct StoredSession {
    pub thread: u64,
    pub harness: String,
    pub session: String,
    pub mark: Option<String>,
    pub sent: Vec<String>,
    pub seen: u64,
}
