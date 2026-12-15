use std::time::Duration;

use futures::StreamExt;
use futures::stream::FuturesUnordered;
use gpui::{Context, SharedString};

use super::lsp_hub::hub_for;
use super::shell::Shell;
use crate::lsp::{ServerKind, Symbol, SymbolsResult};

const SYMBOL_DEBOUNCE: Duration = Duration::from_millis(150);
const LSP_OFF: &str =
    "Symbols need the language server: turn on LSP with the LSP toggle in the title bar.";
const SEARCHING: &str = "Searching…";
const NO_MATCHES: &str = "No symbol matches.";

#[derive(Default)]
pub struct SymbolHits {
    pub query: Option<String>,
    pub list: Vec<Symbol>,
    waiting: usize,
    answered: usize,
    errors: Vec<String>,
    fixed: Option<SharedString>,
}

fn server_order(kind: ServerKind) -> usize {
    ServerKind::ALL
        .iter()
        .position(|k| *k == kind)
        .unwrap_or_default()
}

impl SymbolHits {
    fn fixed(query: String, note: &str) -> Self {
        SymbolHits {
            query: Some(query),
            fixed: Some(note.to_owned().into()),
            ..SymbolHits::default()
        }
    }

    pub fn for_query(&self, query: &str) -> &[Symbol] {
        match &self.query {
            Some(q) if q == query => &self.list,
            _ => &[],
        }
    }

    fn begin(&mut self, query: String, waiting: usize) {
        if self.query.as_ref() != Some(&query) || self.fixed.is_some() {
            self.list.clear();
        }
        self.query = Some(query);
        self.fixed = None;
        self.waiting = waiting;
        self.answered = 0;
        self.errors.clear();
    }

    fn arrive(&mut self, kind: ServerKind, result: SymbolsResult) {
        self.waiting = self.waiting.saturating_sub(1);
        let old = std::mem::take(&mut self.list);
        let (from_kind, mut kept): (Vec<_>, Vec<_>) =
            old.into_iter().partition(|s| s.server() == kind);
        match result {
            Ok(found) => {
                self.answered += 1;
                kept.extend(found.into_iter().map(|new| {
                    let resolved = from_kind
                        .iter()
                        .find(|old| old.same(&new) && !old.needs_resolve());
                    match resolved {
                        Some(old) if new.needs_resolve() => old.clone(),
                        _ => new,
                    }
                }));
            }
            Err(e) => self.errors.push(format!("{}: {e}", kind.program())),
        }
        kept.sort_by_key(|s| server_order(s.server()));
        self.list = kept;
    }

    pub fn store_resolved(&mut self, resolved: &Symbol) {
        if let Some(s) = self.list.iter_mut().find(|s| s.same(resolved)) {
            *s = resolved.clone();
        }
    }

    pub fn note(&self, query: &str) -> Option<SharedString> {
        if self.query.as_deref() != Some(query) {
            return Some(SEARCHING.into());
        }
        if let Some(fixed) = &self.fixed {
            return Some(fixed.clone());
        }
        if !self.list.is_empty() {
            return None;
        }
        if self.waiting > 0 {
            return Some(SEARCHING.into());
        }
        let errors = self.errors.join("\n");
        Some(match (self.answered, errors.is_empty()) {
            (_, true) => NO_MATCHES.into(),
            (0, false) => errors.into(),
            (_, false) => format!("{NO_MATCHES}\n{errors}").into(),
        })
    }
}

impl Shell {
    pub(super) fn search_symbols(
        &mut self,
        query: String,
        generation: u64,
        cx: &mut Context<Self>,
    ) {
        let lsp_on = self.lsp_enabled(cx);
        let live = self.repo.as_ref().and_then(|r| hub_for(r, cx));
        let kinds = self.chrome.search.files.kinds.clone();
        let Some(open) = self.chrome.search.open.as_mut() else {
            return;
        };
        let hub = match (lsp_on, live) {
            (true, Some(live)) if !query.is_empty() => live.hub,
            (true, Some(_)) => {
                open._symbols = None;
                open.symbols = SymbolHits::fixed(query, "Type a name to search symbols.");
                return self.search_rows(cx);
            }
            _ => {
                open._symbols = None;
                open.symbols = SymbolHits::fixed(query, LSP_OFF);
                return self.search_rows(cx);
            }
        };
        open._symbols = Some(cx.spawn(async move |this, cx| {
            cx.background_executor().timer(SYMBOL_DEBOUNCE).await;
            let waits = hub.workspace_symbols(&query, &kinds);
            let waiting = waits.len();
            let begun = this.update(cx, |shell, cx| {
                shell.symbols_step(generation, |s| s.begin(query, waiting), cx)
            });
            if !matches!(begun, Ok(true)) {
                return;
            }
            let mut arriving: FuturesUnordered<_> = waits
                .into_iter()
                .map(|(kind, found)| async move { (kind, found.await) })
                .collect();
            while let Some((kind, result)) = arriving.next().await {
                let delivered = this.update(cx, |shell, cx| {
                    shell.symbols_step(generation, |s| s.arrive(kind, result), cx)
                });
                if !matches!(delivered, Ok(true)) {
                    return;
                }
            }
        }));
    }

    fn symbols_step(
        &mut self,
        generation: u64,
        step: impl FnOnce(&mut SymbolHits),
        cx: &mut Context<Self>,
    ) -> bool {
        let Some(open) = self.chrome.search.open.as_mut() else {
            return false;
        };
        if open.generation != generation {
            return false;
        }
        step(&mut open.symbols);
        self.search_rows(cx);
        true
    }
}
