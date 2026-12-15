use std::collections::HashMap;
use std::sync::Mutex;

use futures::channel::mpsc::{UnboundedReceiver, UnboundedSender, unbounded};

use super::ServerKind;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Status {
    Starting,
    Indexing { message: Option<String> },
    Ready,
    NotFound,
    Crashed(String),
}

pub struct Progress {
    pub token: String,
    pub title: Option<String>,
    pub message: Option<String>,
}

#[derive(Default)]
pub struct Board {
    inner: Mutex<Inner>,
}

#[derive(Default)]
struct Inner {
    map: HashMap<ServerKind, Status>,
    version: u64,
    watchers: Vec<UnboundedSender<u64>>,
}

impl Board {
    pub fn set(&self, kind: ServerKind, status: Status) {
        let mut inner = self.inner.lock().unwrap();
        if inner.map.get(&kind) == Some(&status) {
            return;
        }
        inner.map.insert(kind, status);
        inner.version += 1;
        let version = inner.version;
        inner.watchers.retain(|w| w.unbounded_send(version).is_ok());
    }

    pub fn get(&self, kind: ServerKind) -> Option<Status> {
        self.inner.lock().unwrap().map.get(&kind).cloned()
    }

    pub fn all(&self) -> Vec<(ServerKind, Status)> {
        let inner = self.inner.lock().unwrap();
        ServerKind::ALL
            .into_iter()
            .filter_map(|k| inner.map.get(&k).map(|s| (k, s.clone())))
            .collect()
    }

    pub fn watch(&self) -> UnboundedReceiver<u64> {
        let (tx, rx) = unbounded();
        self.inner.lock().unwrap().watchers.push(tx);
        rx
    }
}
