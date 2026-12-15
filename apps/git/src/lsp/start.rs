use std::path::Path;
use std::time::{Duration, Instant};

use serde_json::json;

use super::actor::{Actor, Pending, Running};
use super::scope::Scope;
use super::status::Status;
use super::{ServerKind, init, launch, transport};

const START_TIMEOUT: Duration = Duration::from_secs(60);
const RESTARTED: &str = "The language server restarted with a new selection";

impl Actor {
    pub fn ensure_started(&mut self) {
        let missing = self.board.get(self.kind) == Some(Status::NotFound);
        if self.running.is_some() || missing || self.backoff.blocks(Instant::now()) {
            return;
        }
        self.start_attempted = true;
        let start = match launch::prepare(self.kind, &self.root, &self.scope) {
            Ok(start) => start,
            Err(status) => {
                self.board.set(self.kind, status);
                return;
            }
        };
        self.board.set(self.kind, Status::Starting);
        let mut piped = match launch::spawn(&start, &self.root) {
            Ok(piped) => piped,
            Err(e) => {
                self.crashed(e.to_string());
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

    pub fn closed(&mut self) {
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

    pub fn covers(&self, path: &Path) -> bool {
        self.scope.covers(self.kind, &self.root, path)
    }

    pub fn set_scope(&mut self, scope: Scope) {
        if self.scope == scope {
            return;
        }
        self.scope = scope;
        self.backoff.reset();
        if !self.start_attempted {
            return;
        }
        if self.kind == ServerKind::Rust && self.initialized && self.scope.0.is_some() {
            self.notify(
                "workspace/didChangeConfiguration",
                json!({ "settings": null }),
            );
            return;
        }
        self.restart();
    }

    fn restart(&mut self) {
        self.running = None;
        self.generation += 1;
        self.initialized = false;
        self.start_deadline = None;
        self.progress.clear();
        for (_, pending) in self.pending.drain() {
            match pending {
                Pending::Nav { reply, .. } => {
                    let _ = reply.send(Err(RESTARTED.to_owned()));
                }
                Pending::Call(call) => {
                    let _ = call.reply.send(Err(RESTARTED.to_owned()));
                }
                Pending::Initialize | Pending::Shutdown => {}
            }
        }
        self.board.set(self.kind, Status::Starting);
        self.ensure_started();
        if self.running.is_none() {
            let message = format!("{} did not restart", self.kind.program());
            for request in std::mem::take(&mut self.queued) {
                let _ = request.reply.send(Err(message.clone()));
            }
            self.fail_calls(&message);
        }
    }
}
