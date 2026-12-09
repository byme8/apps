use std::collections::HashMap;
use std::future::Future;
use std::path::{Path, PathBuf};
use std::pin::Pin;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::mpsc::Sender;
use std::sync::{Arc, Mutex};
use std::task::{Context, Poll};

use futures::channel::mpsc::UnboundedReceiver;
use futures::channel::oneshot;

use serde_json::Value;

use super::actor::{Actor, Msg, NavRequest};
use super::calls::{CallRequest, Reply};
use super::scope::Scope;
use super::status::{Board, Status};
use super::{Location, NavKind, ServerKind};

pub type NavResult = Result<Vec<Location>, String>;
pub type NavFuture = Pin<Box<dyn Future<Output = NavResult> + Send + 'static>>;

static NEXT_OWNER: AtomicU64 = AtomicU64::new(1);
static NEXT_NAV: AtomicU64 = AtomicU64::new(1);

pub struct Hub {
    root: PathBuf,
    board: Arc<Board>,
    servers: Mutex<HashMap<ServerKind, Sender<Msg>>>,
    scopes: Mutex<HashMap<ServerKind, Scope>>,
}

impl Hub {
    pub fn new(root: impl Into<PathBuf>) -> Self {
        Self {
            root: root.into(),
            board: Arc::default(),
            servers: Mutex::default(),
            scopes: Mutex::default(),
        }
    }

    pub fn set_scope(&self, kind: ServerKind, scope: Scope) {
        self.scopes.lock().unwrap().insert(kind, scope.clone());
        if let Some(server) = self.servers.lock().unwrap().get(&kind) {
            let _ = server.send(Msg::Scope(scope));
        }
    }

    pub fn new_owner() -> u64 {
        NEXT_OWNER.fetch_add(1, Ordering::Relaxed)
    }

    pub fn open(&self, owner: u64, path: &Path, text: String) {
        let path = self.absolute(path);
        if let Some(server) = self.server(&path, true) {
            let _ = server.send(Msg::Open(owner, path, text));
        }
    }

    pub fn change(&self, owner: u64, path: &Path, text: String) {
        let path = self.absolute(path);
        if let Some(server) = self.server(&path, false) {
            let _ = server.send(Msg::Change(owner, path, text));
        }
    }

    pub fn close(&self, owner: u64, path: &Path) {
        let path = self.absolute(path);
        if let Some(server) = self.server(&path, false) {
            let _ = server.send(Msg::Close(owner, path));
        }
    }

    pub fn close_owner(&self, owner: u64) {
        for server in self.servers.lock().unwrap().values() {
            let _ = server.send(Msg::CloseOwner(owner));
        }
    }

    pub fn nav(&self, kind: NavKind, path: &Path, line: u32, offset: usize) -> NavFuture {
        let path = self.absolute(path);
        let (reply, rx) = oneshot::channel();
        let token = NEXT_NAV.fetch_add(1, Ordering::Relaxed);
        let request = NavRequest {
            token,
            kind,
            path: path.clone(),
            line,
            offset,
            reply,
        };
        let Some(server) = self.server(&path, true) else {
            return Box::pin(async { Err("no language server for this file".to_owned()) });
        };
        if server.send(Msg::Nav(request)).is_err() {
            return Box::pin(async { Err("language server stopped".to_owned()) });
        }
        Box::pin(Wait {
            rx,
            cancel: Some((server, token)),
        })
    }

    pub(super) fn call(
        &self,
        kind: ServerKind,
        method: &'static str,
        params: Value,
    ) -> Option<Wait<Reply>> {
        let server = self.server_of(kind, true)?;
        let (reply, rx) = oneshot::channel();
        let token = NEXT_NAV.fetch_add(1, Ordering::Relaxed);
        let request = CallRequest {
            token,
            method,
            params,
            reply,
        };
        server.send(Msg::Call(request)).ok()?;
        Some(Wait {
            rx,
            cancel: Some((server, token)),
        })
    }

    pub(super) fn running(&self) -> Vec<ServerKind> {
        self.servers.lock().unwrap().keys().copied().collect()
    }

    pub fn statuses(&self) -> Vec<(ServerKind, Status)> {
        self.board.all()
    }

    pub fn watch(&self) -> UnboundedReceiver<u64> {
        self.board.watch()
    }

    pub fn shutdown(&self) {
        for (_, server) in self.servers.lock().unwrap().drain() {
            let _ = server.send(Msg::Shutdown);
        }
    }

    fn absolute(&self, path: &Path) -> PathBuf {
        if path.is_absolute() {
            path.to_path_buf()
        } else {
            self.root.join(path)
        }
    }

    fn server(&self, path: &Path, spawn: bool) -> Option<Sender<Msg>> {
        self.server_of(ServerKind::for_path(path)?, spawn)
    }

    fn server_of(&self, kind: ServerKind, spawn: bool) -> Option<Sender<Msg>> {
        let mut servers = self.servers.lock().unwrap();
        if !spawn {
            return servers.get(&kind).cloned();
        }
        let server = servers.entry(kind).or_insert_with(|| {
            let scope = self.scopes.lock().unwrap().get(&kind).cloned();
            let scope = scope.unwrap_or_default();
            Actor::spawn(kind, self.root.clone(), self.board.clone(), scope)
        });
        Some(server.clone())
    }
}

impl Drop for Hub {
    fn drop(&mut self) {
        self.shutdown();
    }
}

pub(super) struct Wait<T> {
    rx: oneshot::Receiver<Result<T, String>>,
    cancel: Option<(Sender<Msg>, u64)>,
}

impl<T> Future for Wait<T> {
    type Output = Result<T, String>;

    fn poll(mut self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<Self::Output> {
        let Poll::Ready(result) = Pin::new(&mut self.rx).poll(cx) else {
            return Poll::Pending;
        };
        self.cancel = None;
        Poll::Ready(result.unwrap_or_else(|_| Err("language server stopped".to_owned())))
    }
}

impl<T> Drop for Wait<T> {
    fn drop(&mut self) {
        if let Some((server, token)) = self.cancel.take() {
            let _ = server.send(Msg::Cancel(token));
        }
    }
}
