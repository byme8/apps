use serde_json::{Value, json};

use super::actor::{Actor, Msg, Pending};
use super::encoding::Encoding;
use super::status::{Progress, Status};
use super::{init, launch};

const METHOD_NOT_FOUND: i64 = -32601;
const SETTLE: std::time::Duration = std::time::Duration::from_millis(1500);

impl Actor {
    pub fn incoming(&mut self, value: Value) {
        let method = value
            .get("method")
            .and_then(Value::as_str)
            .map(str::to_owned);
        let id = value.get("id").cloned();
        match (method, id) {
            (Some(method), Some(id)) => self.server_request(&method, id, &value["params"]),
            (Some(method), None) => self.server_notification(&method, &value["params"]),
            (None, Some(id)) => self.response(id, value),
            (None, None) => {}
        }
    }

    fn server_request(&mut self, method: &str, id: Value, params: &Value) {
        let result = match method {
            "workspace/configuration" => {
                let section = init::section(self.kind);
                let items = params["items"].as_array().cloned().unwrap_or_default();
                let answer = |item: &Value| match item["section"].as_str() {
                    Some(s) if !section.is_empty() && s == section => {
                        init::settings(self.kind, &self.root, &self.scope)
                    }
                    _ => Value::Null,
                };
                Value::Array(items.iter().map(answer).collect())
            }
            "workspace/workspaceFolders" => init::workspace_folders(&self.root),
            "window/workDoneProgress/create"
            | "client/registerCapability"
            | "client/unregisterCapability"
            | "window/showMessageRequest"
            | "workspace/semanticTokens/refresh"
            | "workspace/inlayHint/refresh"
            | "workspace/codeLens/refresh"
            | "workspace/diagnostic/refresh" => Value::Null,
            _ => {
                let error = json!({ "code": METHOD_NOT_FOUND, "message": format!("unsupported: {method}") });
                self.write(json!({ "jsonrpc": "2.0", "id": id, "error": error }));
                return;
            }
        };
        self.write(json!({ "jsonrpc": "2.0", "id": id, "result": result }));
    }

    fn server_notification(&mut self, method: &str, params: &Value) {
        if method != "$/progress" {
            return;
        }
        let token = match &params["token"] {
            Value::String(s) => s.clone(),
            other => other.to_string(),
        };
        let value = &params["value"];
        let text = |key: &str| value.get(key).and_then(Value::as_str).map(str::to_owned);
        match value.get("kind").and_then(Value::as_str) {
            Some("begin") => {
                self.progress.retain(|p| p.token != token);
                self.progress.push(Progress {
                    token,
                    title: text("title"),
                    message: text("message"),
                });
            }
            Some("report") => {
                if let Some(entry) = self.progress.iter_mut().find(|p| p.token == token)
                    && let Some(message) = text("message")
                {
                    entry.message = Some(message);
                }
            }
            Some("end") => self.progress.retain(|p| p.token != token),
            _ => return,
        }
        self.publish_progress();
    }

    pub fn publish_progress(&self) {
        if !self.initialized {
            return;
        }
        let status = match self.progress.last() {
            Some(p) => Status::Indexing {
                message: match (&p.title, &p.message) {
                    (Some(title), Some(message)) => Some(format!("{title}: {message}")),
                    (title, message) => title.clone().or(message.clone()),
                },
            },
            None => Status::Ready,
        };
        self.board.set(self.kind, status);
    }

    fn response(&mut self, id: Value, value: Value) {
        let Some(id) = id.as_i64() else {
            return;
        };
        let Some(pending) = self.pending.remove(&id) else {
            return;
        };
        let error = value.get("error").map(|e| {
            e.get("message")
                .and_then(Value::as_str)
                .unwrap_or("request failed")
                .to_owned()
        });
        let result = value.get("result").cloned().unwrap_or(Value::Null);
        match pending {
            Pending::Initialize if self.stopping => {}
            Pending::Initialize => match error {
                Some(message) => self.fail(launch::initialize_error(self.kind, &message)),
                None => self.initialized_with(&result),
            },
            Pending::Shutdown => self.send_exit(),
            Pending::Nav { reply, .. } => {
                let outcome = match error {
                    Some(message) => Err(message),
                    None => Ok(self.locations(result)),
                };
                let _ = reply.send(outcome);
            }
            Pending::Call(call) => self.call_reply(call, result, error),
        }
    }

    fn initialized_with(&mut self, result: &Value) {
        let kind = result["capabilities"]["positionEncoding"]
            .as_str()
            .map(|s| lsp_types::PositionEncodingKind::from(s.to_owned()));
        self.encoding = Encoding::from_kind(kind.as_ref());
        self.calls.resolves_symbols =
            result["capabilities"]["workspaceSymbolProvider"]["resolveProvider"]
                .as_bool()
                .unwrap_or(false);
        self.notify("initialized", json!({}));
        self.initialized = true;
        self.start_deadline = None;
        let paths: Vec<_> = self.docs.keys().cloned().collect();
        for path in paths {
            self.did_open(&path);
        }
        if self.progress.is_empty() {
            self.board
                .set(self.kind, Status::Indexing { message: None });
        } else {
            self.publish_progress();
        }
        launch::after(self.tx.clone(), SETTLE, Msg::Settle(self.generation));
        self.flush_queue();
    }
}
