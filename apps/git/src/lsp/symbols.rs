use std::future::Future;
use std::path::PathBuf;
use std::pin::Pin;

use lsp_types::{OneOf, WorkspaceSymbol, WorkspaceSymbolResponse};
use serde_json::{Value, json};

use super::calls::Reply;
use super::encoding::Encoding;
use super::{Hub, ServerKind};

pub type SymbolsResult = Result<Vec<Symbol>, String>;
pub type SymbolsFuture = Pin<Box<dyn Future<Output = SymbolsResult> + Send + 'static>>;
pub type ResolveFuture = Pin<Box<dyn Future<Output = Symbol> + Send + 'static>>;

#[derive(Clone)]
pub struct Symbol {
    pub name: String,
    pub kind: String,
    pub container: Option<String>,
    pub path: PathBuf,
    pub line: Option<u32>,
    character: u32,
    encoding: Encoding,
    server: ServerKind,
    unresolved: Option<Value>,
    origin: String,
}

impl Symbol {
    pub fn server(&self) -> ServerKind {
        self.server
    }

    pub fn same(&self, other: &Symbol) -> bool {
        self.server == other.server
            && self.origin == other.origin
            && self.name == other.name
            && self.kind == other.kind
            && self.container == other.container
            && self.path == other.path
    }

    pub fn offset_in(&self, line: &str) -> usize {
        self.encoding.byte_offset(line, self.character)
    }

    pub fn needs_resolve(&self) -> bool {
        self.unresolved.is_some()
    }

    fn located(mut self, ws: &WorkspaceSymbol) -> Self {
        if let OneOf::Left(l) = &ws.location {
            self.line = Some(l.range.start.line);
            self.character = l.range.start.character;
            self.unresolved = None;
        }
        self
    }
}

fn parse(server: ServerKind, reply: Reply) -> Vec<Symbol> {
    let make = |name: String, kind, container, uri: &lsp_types::Url| -> Option<Symbol> {
        Some(Symbol {
            name,
            kind: format!("{kind:?}"),
            container,
            path: uri.to_file_path().ok()?,
            line: None,
            character: 0,
            encoding: reply.encoding,
            server,
            unresolved: None,
            origin: String::new(),
        })
    };
    let origin = |symbol: &mut Symbol, raw: String| {
        symbol.origin = match symbol.line {
            Some(line) => format!("{line}:{}", symbol.character),
            None => raw,
        };
    };
    match serde_json::from_value::<Option<WorkspaceSymbolResponse>>(reply.value.clone()) {
        Ok(Some(WorkspaceSymbolResponse::Flat(list))) => list
            .into_iter()
            .filter_map(|s| {
                let start = s.location.range.start;
                let mut symbol = make(s.name, s.kind, s.container_name, &s.location.uri)?;
                symbol.line = Some(start.line);
                symbol.character = start.character;
                origin(&mut symbol, String::new());
                Some(symbol)
            })
            .collect(),
        Ok(Some(WorkspaceSymbolResponse::Nested(list))) => list
            .into_iter()
            .filter_map(|ws| {
                let uri = match &ws.location {
                    OneOf::Left(l) => l.uri.clone(),
                    OneOf::Right(w) => w.uri.clone(),
                };
                let mut symbol = make(ws.name.clone(), ws.kind, ws.container_name.clone(), &uri)?;
                if matches!(ws.location, OneOf::Right(_)) && reply.resolves_symbols {
                    symbol.unresolved = serde_json::to_value(&ws).ok();
                }
                let mut symbol = symbol.located(&ws);
                let raw = serde_json::to_string(&ws).unwrap_or_default();
                origin(&mut symbol, raw);
                Some(symbol)
            })
            .collect(),
        Ok(None) | Err(_) => Vec::new(),
    }
}

impl Hub {
    pub fn workspace_symbols(
        &self,
        query: &str,
        also: &[ServerKind],
    ) -> Vec<(ServerKind, SymbolsFuture)> {
        let mut kinds = self.running();
        for kind in also {
            if !kinds.contains(kind) {
                kinds.push(*kind);
            }
        }
        kinds
            .into_iter()
            .filter_map(|kind| {
                let wait = self.call(kind, "workspace/symbol", json!({ "query": query }))?;
                let found: SymbolsFuture =
                    Box::pin(async move { wait.await.map(|reply| parse(kind, reply)) });
                Some((kind, found))
            })
            .collect()
    }

    pub fn resolve_symbol(&self, symbol: Symbol) -> ResolveFuture {
        let Some(raw) = symbol.unresolved.clone() else {
            return Box::pin(async move { symbol });
        };
        let wait = self.call(symbol.server, "workspaceSymbol/resolve", raw);
        Box::pin(async move {
            let Some(wait) = wait else {
                return symbol;
            };
            let resolved = wait
                .await
                .ok()
                .and_then(|r| serde_json::from_value::<WorkspaceSymbol>(r.value).ok());
            match resolved {
                Some(ws) => symbol.located(&ws),
                None => symbol,
            }
        })
    }
}
