use std::collections::BTreeMap;

use rust_database::{Query, Result, Snapshot};

use super::entities::{StoredPromise, StoredSession};
use super::writes::Writes;
use super::{all, first, session_of};
use crate::thread::context::promised::Promise;
use crate::thread::session::SessionState;

impl From<StoredPromise> for Promise {
    fn from(stored: StoredPromise) -> Self {
        Self {
            id: stored.id,
            name: stored.name,
            told_with: stored.told_with,
        }
    }
}

impl From<&Promise> for StoredPromise {
    fn from(promise: &Promise) -> Self {
        Self {
            id: promise.id.clone(),
            name: promise.name.clone(),
            told_with: promise.told_with.clone(),
        }
    }
}

fn of_thread(thread: u64) -> Query<StoredSession> {
    Query::group(thread)
}

pub fn read(view: &Snapshot, thread: u64) -> Result<BTreeMap<String, SessionState>> {
    let rows = all(view, of_thread(thread))?.into_iter();
    let sessions = rows.map(|row| {
        let session = SessionState {
            id: row.value.session,
            mark: row.value.mark,
            sent: row.value.sent,
            seen: row.value.seen,
            is_to_fork: row.value.is_to_fork,
            has_symbols: row.value.has_symbols,
            promised: row.value.promised.into_iter().map(Promise::from).collect(),
        };
        (row.value.harness, session)
    });
    Ok(sessions.collect())
}

pub fn write(
    view: &Snapshot,
    writes: &mut Writes,
    thread: u64,
    sessions: &[(String, SessionState)],
) -> Result<()> {
    for (harness, session) in sessions {
        let found = first(view, &session_of(thread, harness))?;
        let session = StoredSession {
            thread,
            harness: harness.clone(),
            session: session.id.clone(),
            mark: session.mark.clone(),
            sent: session.sent.clone(),
            seen: session.seen,
            is_to_fork: session.is_to_fork,
            has_symbols: session.has_symbols,
            promised: session.promised.iter().map(StoredPromise::from).collect(),
        };
        writes.put(found, session);
    }
    Ok(())
}

pub fn drop_others(view: &Snapshot, writes: &mut Writes, thread: u64, kept: &str) -> Result<()> {
    let mut sessions = all(view, of_thread(thread))?;
    sessions.retain(|row| row.value.harness != kept);
    writes.delete_all(sessions);
    Ok(())
}
