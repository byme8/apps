use rust_database::Layout;
use serde::{Deserialize, Serialize};

use crate::store::conversation::entities;

#[derive(Layout, Serialize, Deserialize)]
pub struct StoredSession {
    pub thread: u64,
    pub harness: String,
    pub session: String,
    pub mark: Option<String>,
    pub sent: Vec<String>,
    pub seen: u64,
    pub is_to_fork: bool,
    pub has_symbols: bool,
}

impl From<StoredSession> for entities::StoredSession {
    fn from(old: StoredSession) -> Self {
        Self {
            thread: old.thread,
            harness: old.harness,
            session: old.session,
            mark: old.mark,
            sent: old.sent,
            seen: old.seen,
            is_to_fork: old.is_to_fork,
            has_symbols: old.has_symbols,
            promised: Vec::new(),
        }
    }
}
