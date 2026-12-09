use std::collections::{HashMap, HashSet};
use std::path::PathBuf;
use std::process::ChildStdin;
use std::sync::Arc;
use std::sync::mpsc::{Receiver, RecvTimeoutError, Sender};
use std::time::Instant;

use futures::channel::oneshot;
use serde_json::{Value, json};

use super::backoff::Backoff;
use super::calls::{CallPending, CallRequest, Calls};
use super::encoding::Encoding;
use super::hub::NavResult;
use super::scope::Scope;
use super::status::{Board, Progress, Status};
use super::{NavKind, ServerKind, transport};
use crate::git::cmd::Piped;

pub enum Msg {
    Open(u64, PathBuf, String),
    Change(u64, PathBuf, String),
    Close(u64, PathBuf),
    CloseOwner(u64),
    Nav(NavRequest),
    Call(CallRequest),
    Cancel(u64),
    Scope(Scope),
    Shutdown,
    Incoming(u64, Value),
    ProtocolError(u64, String),
    Closed(u64),
    Settle(u64),
}

pub struct NavRequest {
    pub token: u64,
    pub kind: NavKind,
    pub path: PathBuf,
    pub line: u32,
    pub offset: usize,
    pub reply: oneshot::Sender<NavResult>,
}

#[derive(Default)]
pub struct Doc {
    pub text: String,
    pub version: i32,
    pub owners: HashSet<u64>,
}

pub enum Pending {
    Initialize,
    Shutdown,
    Nav {
        token: u64,
        reply: oneshot::Sender<NavResult>,
        deadline: Instant,
    },
    Call(CallPending),
}

pub struct Running {
    pub stdin: ChildStdin,
    pub piped: Piped,
}

pub struct Actor {
    pub kind: ServerKind,
    pub root: PathBuf,
    pub scope: Scope,
    pub board: Arc<Board>,
    pub tx: Sender<Msg>,
    pub docs: HashMap<PathBuf, Doc>,
    pub running: Option<Running>,
    pub generation: u64,
    next_id: i64,
    pub pending: HashMap<i64, Pending>,
    pub queued: Vec<NavRequest>,
    pub calls: Calls,
    pub encoding: Encoding,
    pub initialized: bool,
    pub progress: Vec<Progress>,
    pub start_attempted: bool,
    pub start_deadline: Option<Instant>,
    pub backoff: Backoff,
    pub stopping: bool,
    pub stop_deadline: Option<Instant>,
    pub exit_sent: bool,
    pub finished: bool,
}

impl Actor {
    pub fn spawn(kind: ServerKind, root: PathBuf, board: Arc<Board>, scope: Scope) -> Sender<Msg> {
        let (tx, rx) = std::sync::mpsc::channel();
        let actor = Actor {
            kind,
            root,
            scope,
            board,
            tx: tx.clone(),
            docs: HashMap::new(),
            running: None,
            generation: 0,
            next_id: 0,
            pending: HashMap::new(),
            queued: Vec::new(),
            calls: Calls::default(),
            encoding: Encoding::Utf16,
            initialized: false,
            progress: Vec::new(),
            start_attempted: false,
            start_deadline: None,
            backoff: Backoff::default(),
            stopping: false,
            stop_deadline: None,
            exit_sent: false,
            finished: false,
        };
        std::thread::Builder::new()
            .name(format!("lsp-{}", kind.program()))
            .spawn(move || actor.run(rx))
            .expect("spawn lsp server thread");
        tx
    }

    fn run(mut self, rx: Receiver<Msg>) {
        while !self.finished {
            let msg = match self.next_deadline() {
                Some(at) => match rx.recv_timeout(at.saturating_duration_since(Instant::now())) {
                    Ok(msg) => Some(msg),
                    Err(RecvTimeoutError::Timeout) => None,
                    Err(RecvTimeoutError::Disconnected) => break,
                },
                None => match rx.recv() {
                    Ok(msg) => Some(msg),
                    Err(_) => break,
                },
            };
            if let Some(msg) = msg {
                self.handle(msg);
            }
            self.expire(Instant::now());
        }
        self.running = None;
    }

    fn handle(&mut self, msg: Msg) {
        let from_server = matches!(
            msg,
            Msg::Incoming(..) | Msg::ProtocolError(..) | Msg::Closed(_)
        );
        if self.stopping && !from_server {
            return;
        }
        match msg {
            Msg::Open(owner, path, text) => self.open_doc(owner, path, text),
            Msg::Change(owner, path, text) => self.change_doc(owner, &path, text),
            Msg::Close(owner, path) => self.close_doc(owner, &path),
            Msg::CloseOwner(owner) => self.close_owner(owner),
            Msg::Nav(request) => self.nav(request),
            Msg::Call(request) => self.call(request),
            Msg::Cancel(token) => self.cancel(token),
            Msg::Scope(scope) => self.set_scope(scope),
            Msg::Shutdown => self.begin_shutdown(),
            Msg::Incoming(g, value) if g == self.generation => self.incoming(value),
            Msg::ProtocolError(g, message) if g == self.generation => self.fail(format!(
                "{} sent an invalid message: {message}",
                self.kind.program()
            )),
            Msg::Closed(g) if g == self.generation => self.closed(),
            Msg::Settle(g) if g == self.generation => self.publish_progress(),
            Msg::Incoming(..) | Msg::ProtocolError(..) | Msg::Closed(_) | Msg::Settle(_) => {}
        }
    }

    pub fn request(&mut self, method: &str, params: Value, pending: Pending) {
        self.next_id += 1;
        let id = self.next_id;
        self.pending.insert(id, pending);
        self.write(json!({ "jsonrpc": "2.0", "id": id, "method": method, "params": params }));
    }

    pub fn notify(&mut self, method: &str, params: Value) {
        self.write(json!({ "jsonrpc": "2.0", "method": method, "params": params }));
    }

    pub fn write(&mut self, message: Value) {
        if !self.stopping {
            self.write_raw(&message);
        }
    }

    pub fn write_raw(&mut self, message: &Value) {
        if let Some(running) = self.running.as_mut() {
            let _ = transport::write_message(&mut running.stdin, message);
        }
    }

    pub fn fail(&mut self, message: String) {
        self.running = None;
        self.initialized = false;
        self.start_deadline = None;
        self.pending.clear();
        if self.stopping {
            self.finished = true;
            return;
        }
        for request in std::mem::take(&mut self.queued) {
            let _ = request.reply.send(Err(message.clone()));
        }
        self.fail_calls(&message);
        self.crashed(message);
    }

    pub fn crashed(&mut self, message: String) {
        self.backoff.crashed(&message, Instant::now());
        self.board.set(self.kind, Status::Crashed(message));
    }
}
