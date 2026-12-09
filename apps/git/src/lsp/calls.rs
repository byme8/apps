use std::time::Instant;

use futures::channel::oneshot;
use serde_json::Value;

use super::actor::{Actor, Pending};
use super::encoding::Encoding;
use super::status::Status;
use super::stop::NAV_TIMEOUT;

pub struct Reply {
    pub value: Value,
    pub encoding: Encoding,
    pub resolves_symbols: bool,
}

pub type CallResult = Result<Reply, String>;

pub struct CallRequest {
    pub token: u64,
    pub method: &'static str,
    pub params: Value,
    pub reply: oneshot::Sender<CallResult>,
}

pub struct CallPending {
    pub token: u64,
    pub reply: oneshot::Sender<CallResult>,
    pub deadline: Instant,
}

#[derive(Default)]
pub struct Calls {
    pub queued: Vec<CallRequest>,
    pub resolves_symbols: bool,
}

impl Actor {
    pub fn call(&mut self, request: CallRequest) {
        if self.initialized {
            return self.send_call(request);
        }
        self.ensure_started();
        match self.board.get(self.kind) {
            Some(Status::NotFound) => {
                let _ = request
                    .reply
                    .send(Err(format!("{} not found", self.kind.program())));
            }
            Some(Status::Crashed(message)) if self.running.is_none() => {
                let _ = request.reply.send(Err(message));
            }
            _ => self.calls.queued.push(request),
        }
    }

    pub fn send_call(&mut self, request: CallRequest) {
        let pending = Pending::Call(CallPending {
            token: request.token,
            reply: request.reply,
            deadline: Instant::now() + NAV_TIMEOUT,
        });
        self.request(request.method, request.params, pending);
    }

    pub fn call_reply(&self, pending: CallPending, value: Value, error: Option<String>) {
        let outcome = match error {
            Some(message) => Err(message),
            None => Ok(Reply {
                value,
                encoding: self.encoding,
                resolves_symbols: self.calls.resolves_symbols,
            }),
        };
        let _ = pending.reply.send(outcome);
    }

    pub fn fail_calls(&mut self, message: &str) {
        for request in std::mem::take(&mut self.calls.queued) {
            let _ = request.reply.send(Err(message.to_owned()));
        }
    }
}
