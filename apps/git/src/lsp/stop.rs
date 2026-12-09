use std::time::{Duration, Instant};

use serde_json::{Value, json};

use super::actor::{Actor, Pending};

const SHUTDOWN_GRACE: Duration = Duration::from_secs(2);
const EXIT_GRACE: Duration = Duration::from_secs(1);
pub const NAV_TIMEOUT: Duration = Duration::from_secs(30);
const NAV_TIMED_OUT: &str = "The language server did not answer in time";

impl Pending {
    fn deadline(&self) -> Option<Instant> {
        match self {
            Pending::Nav { deadline, .. } => Some(*deadline),
            Pending::Call(call) => Some(call.deadline),
            Pending::Initialize | Pending::Shutdown => None,
        }
    }

    fn token(&self) -> Option<u64> {
        match self {
            Pending::Nav { token, .. } => Some(*token),
            Pending::Call(call) => Some(call.token),
            Pending::Initialize | Pending::Shutdown => None,
        }
    }
}

impl Actor {
    pub fn next_deadline(&self) -> Option<Instant> {
        let requests = self.pending.values().filter_map(Pending::deadline);
        requests
            .chain(self.start_deadline)
            .chain(self.stop_deadline)
            .min()
    }

    pub fn expire(&mut self, now: Instant) {
        let late: Vec<i64> = self
            .pending
            .iter()
            .filter(|(_, p)| p.deadline().is_some_and(|at| at <= now))
            .map(|(id, _)| *id)
            .collect();
        for id in late {
            match self.pending.remove(&id) {
                Some(Pending::Nav { reply, .. }) => {
                    let _ = reply.send(Err(NAV_TIMED_OUT.to_owned()));
                }
                Some(Pending::Call(call)) => {
                    let _ = call.reply.send(Err(NAV_TIMED_OUT.to_owned()));
                }
                _ => continue,
            }
            self.cancel_request(id);
        }
        if self.start_deadline.is_some_and(|at| at <= now) {
            self.start_deadline = None;
            if !self.initialized && self.running.is_some() {
                self.fail(format!("{} did not start in time", self.kind.program()));
            }
        }
        if self.stop_deadline.is_some_and(|at| at <= now) {
            if self.exit_sent {
                self.finished = true;
            } else {
                self.send_exit();
            }
        }
    }

    pub fn cancel(&mut self, token: u64) {
        self.queued.retain(|r| r.token != token);
        self.calls.queued.retain(|r| r.token != token);
        let id = self
            .pending
            .iter()
            .find_map(|(id, p)| (p.token() == Some(token)).then_some(*id));
        if let Some(id) = id {
            self.pending.remove(&id);
            self.cancel_request(id);
        }
    }

    fn cancel_request(&mut self, id: i64) {
        self.notify("$/cancelRequest", json!({ "id": id }));
    }

    pub fn begin_shutdown(&mut self) {
        self.queued.clear();
        self.calls.queued.clear();
        self.pending.retain(|_, p| p.token().is_none());
        if self.running.is_none() {
            self.finished = true;
            return;
        }
        self.request("shutdown", Value::Null, Pending::Shutdown);
        self.stopping = true;
        self.start_deadline = None;
        self.stop_deadline = Some(Instant::now() + SHUTDOWN_GRACE);
    }

    pub fn send_exit(&mut self) {
        self.write_raw(&json!({ "jsonrpc": "2.0", "method": "exit" }));
        self.exit_sent = true;
        self.stop_deadline = Some(Instant::now() + EXIT_GRACE);
    }
}
