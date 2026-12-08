use std::collections::{HashMap, HashSet};
use std::path::PathBuf;
use std::process::ChildStdin;
use std::sync::Arc;
use std::sync::mpsc::{Receiver, RecvTimeoutError, Sender};
use std::time::{Duration, Instant};

use futures::channel::oneshot;
use serde_json::{Value, json};

use super::encoding::Encoding;
use super::hub::NavResult;
use super::status::{Board, Status};
use super::{NavKind, ServerKind, init, launch, transport};
use crate::git::cmd::Piped;

const START_TIMEOUT: Duration = Duration::from_secs(60);

pub enum Msg {
    Open(u64, PathBuf, String),
    Change(u64, PathBuf, String),
    Close(u64, PathBuf),
    CloseOwner(u64),
    Nav(NavRequest),
    Cancel(u64),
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
}

pub struct Progress {
    pub token: String,
    pub title: Option<String>,
    pub message: Option<String>,
}

pub struct Running {
    stdin: ChildStdin,
    piped: Piped,
}

pub struct Actor {
    pub kind: ServerKind,
    pub root: PathBuf,
    pub board: Arc<Board>,
    pub tx: Sender<Msg>,
    pub docs: HashMap<PathBuf, Doc>,
    pub running: Option<Running>,
    pub generation: u64,
    next_id: i64,
    pub pending: HashMap<i64, Pending>,
    pub queued: Vec<NavRequest>,
    pub encoding: Encoding,
    pub initialized: bool,
    pub progress: Vec<Progress>,
    pub start_attempted: bool,
    pub start_deadline: Option<Instant>,
    pub stopping: bool,
    pub stop_deadline: Option<Instant>,
    pub exit_sent: bool,
    pub finished: bool,
}

impl Actor {
    pub fn spawn(kind: ServerKind, root: PathBuf, board: Arc<Board>) -> Sender<Msg> {
        let (tx, rx) = std::sync::mpsc::channel();
        let actor = Actor {
            kind,
            root,
            board,
            tx: tx.clone(),
            docs: HashMap::new(),
            running: None,
            generation: 0,
            next_id: 0,
            pending: HashMap::new(),
            queued: Vec::new(),
            encoding: Encoding::Utf16,
            initialized: false,
            progress: Vec::new(),
            start_attempted: false,
            start_deadline: None,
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
            Msg::Cancel(token) => self.cancel(token),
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

    pub fn ensure_started(&mut self) {
        if self.running.is_some() || self.board.get(self.kind) == Some(Status::NotFound) {
            return;
        }
        self.start_attempted = true;
        let Some(start) = launch::prepare(self.kind, &self.root) else {
            self.board.set(self.kind, Status::NotFound);
            return;
        };
        self.board.set(self.kind, Status::Starting);
        let mut piped = match launch::spawn(&start, &self.root) {
            Ok(piped) => piped,
            Err(e) => {
                self.board.set(self.kind, Status::Crashed(e.to_string()));
                return;
            }
        };
        let (Some(stdin), Some(stdout)) = (piped.stdin.take(), piped.stdout.take()) else {
            return;
        };
        self.generation += 1;
        transport::spawn_reader(stdout, self.generation, self.tx.clone());
        self.running = Some(Running { stdin, piped });
        self.progress.clear();
        self.start_deadline = Some(Instant::now() + START_TIMEOUT);
        let params = init::initialize_params(&self.root, start.options);
        self.request("initialize", params, Pending::Initialize);
    }

    fn closed(&mut self) {
        let status = self
            .running
            .as_mut()
            .and_then(|r| r.piped.child.try_wait().ok().flatten());
        let message = match status {
            Some(status) => format!("{} exited ({status})", self.kind.program()),
            None => format!("{} closed its output", self.kind.program()),
        };
        self.fail(message);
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
        self.board.set(self.kind, Status::Crashed(message));
    }
}
