use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::time::Instant;

use lsp_types::GotoDefinitionResponse;
use serde_json::{Value, json};

use super::actor::{Actor, NavRequest, Pending};
use super::encoding::{Encoding, line_of};
use super::status::Status;
use super::stop::NAV_TIMEOUT;
use super::{Location, NavKind, init};

impl Actor {
    pub fn nav(&mut self, request: NavRequest) {
        if !self.covers(&request.path) {
            let message = "This file is outside the folder selected for LSP";
            let _ = request.reply.send(Err(message.to_owned()));
            return;
        }
        if self.initialized {
            self.send_nav(request);
            return;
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
            _ => self.queued.push(request),
        }
    }

    pub fn flush_queue(&mut self) {
        for request in std::mem::take(&mut self.queued) {
            self.send_nav(request);
        }
        for request in std::mem::take(&mut self.calls.queued) {
            self.send_call(request);
        }
    }

    fn text_of(&self, path: &Path) -> Option<String> {
        match self.docs.get(path) {
            Some(doc) => Some(doc.text.clone()),
            None => std::fs::read_to_string(path).ok(),
        }
    }

    pub fn send_nav(&mut self, request: NavRequest) {
        if !self.docs.contains_key(&request.path)
            && let Ok(text) = std::fs::read_to_string(&request.path)
        {
            self.track(request.path.clone(), text);
        }
        let character = match self.encoding {
            Encoding::Utf8 => request.offset as u32,
            encoding => {
                let text = self.text_of(&request.path).unwrap_or_default();
                encoding.to_lsp(line_of(&text, request.line), request.offset)
            }
        };
        let mut params = json!({
            "textDocument": { "uri": init::uri(&request.path) },
            "position": { "line": request.line, "character": character },
        });
        let method = match request.kind {
            NavKind::Definition => "textDocument/definition",
            NavKind::Implementation => "textDocument/implementation",
            NavKind::References => {
                params["context"] = json!({ "includeDeclaration": false });
                "textDocument/references"
            }
        };
        let pending = Pending::Nav {
            token: request.token,
            reply: request.reply,
            deadline: Instant::now() + NAV_TIMEOUT,
        };
        self.request(method, params, pending);
    }

    pub fn locations(&self, result: Value) -> Vec<Location> {
        let raw: Vec<(PathBuf, u32, u32)> =
            match serde_json::from_value::<Option<GotoDefinitionResponse>>(result) {
                Ok(Some(GotoDefinitionResponse::Scalar(l))) => {
                    target(&l.uri, l.range.start).into_iter().collect()
                }
                Ok(Some(GotoDefinitionResponse::Array(list))) => list
                    .iter()
                    .flat_map(|l| target(&l.uri, l.range.start))
                    .collect(),
                Ok(Some(GotoDefinitionResponse::Link(links))) => links
                    .iter()
                    .flat_map(|l| target(&l.target_uri, l.target_selection_range.start))
                    .collect(),
                Ok(None) | Err(_) => Vec::new(),
            };
        if self.encoding == Encoding::Utf8 {
            return raw
                .into_iter()
                .map(|(path, line, character)| Location {
                    path,
                    line,
                    offset: character as usize,
                })
                .collect();
        }
        let mut texts: HashMap<PathBuf, String> = HashMap::new();
        raw.into_iter()
            .map(|(path, line, character)| {
                let text = texts
                    .entry(path.clone())
                    .or_insert_with(|| self.text_of(&path).unwrap_or_default());
                let offset = self.encoding.byte_offset(line_of(text, line), character);
                Location { path, line, offset }
            })
            .collect()
    }
}

fn target(uri: &lsp_types::Url, start: lsp_types::Position) -> Option<(PathBuf, u32, u32)> {
    let path = uri.to_file_path().ok()?;
    Some((path, start.line, start.character))
}
