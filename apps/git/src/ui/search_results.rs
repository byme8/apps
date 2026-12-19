use std::path::Path;

use gpui::{AppContext, Context};
use ui_kit_gpui::search_panel::SearchRow;

use super::lsp_hub::canonical_root;
use super::search_actions::{catalog, rank_actions};
use super::search_everywhere::{Hit, SCOPE_ACTIONS, SCOPE_ALL, SCOPE_FILES, SCOPE_SYMBOLS};
use super::search_rank::{ALL_ACTIONS_MAX, ALL_FILES_MAX, SHOWN_MAX, rank_files};
use super::shell::Shell;
use crate::lsp::Symbol;

pub fn display_path(repo: &Path, canonical: Option<&Path>, path: &Path) -> String {
    let rel = path
        .strip_prefix(repo)
        .ok()
        .or_else(|| path.strip_prefix(canonical?).ok());
    rel.unwrap_or(path).to_string_lossy().replace('\\', "/")
}

fn file_row(rel: &str) -> SearchRow {
    match rel.rsplit_once('/') {
        Some((dir, name)) => SearchRow::new(name.to_owned()).detail(dir.to_owned()),
        None => SearchRow::new(rel.to_owned()),
    }
}

fn symbol_row(symbol: &Symbol, shown: String) -> SearchRow {
    let detail = match &symbol.container {
        Some(c) if !c.is_empty() => format!("{c} · {shown}"),
        _ => shown,
    };
    SearchRow::new(symbol.name.clone())
        .detail(detail)
        .trailing(symbol.kind.clone())
}

fn action_row(i: usize, keys: &[String]) -> SearchRow {
    let action = &catalog()[i];
    let row = SearchRow::new(action.title).detail(action.group);
    match keys.get(i).filter(|k| !k.is_empty()) {
        Some(k) => row.trailing(k.clone()),
        None => row,
    }
}

impl Hit {
    pub fn same(&self, other: &Hit) -> bool {
        match (self, other) {
            (Hit::File(a), Hit::File(b)) => a == b,
            (Hit::Symbol(a), Hit::Symbol(b)) => a.same(b),
            (Hit::Action(a), Hit::Action(b)) => a == b,
            _ => false,
        }
    }
}

impl Shell {
    pub(super) fn search_refresh(&mut self, cx: &mut Context<Self>) {
        let list = self.chrome.search.files.list.clone();
        let git = !self.plain_folder();
        let Some(open) = self.chrome.search.open.as_mut() else {
            return;
        };
        let (query, scope) = {
            let panel = open.panel.read(cx);
            (panel.query(cx), panel.scope())
        };
        open.generation += 1;
        let generation = open.generation;
        let scope_changed = open.shown_for.as_ref().is_some_and(|(_, s)| *s != scope);
        open.actions = rank_actions(&query, git);
        if scope == SCOPE_ACTIONS {
            self.search_rows(cx);
            return;
        }
        if scope != SCOPE_SYMBOLS {
            let ranked = cx.background_spawn({
                let query = query.clone();
                async move { rank_files(&list, &query) }
            });
            open._rank = Some(cx.spawn({
                let query = query.clone();
                async move |this, cx| {
                    let files = ranked.await;
                    let _ = this.update(cx, |shell, cx| {
                        let Some(open) = shell.chrome.search.open.as_mut() else {
                            return;
                        };
                        if open.generation == generation {
                            open.files = files;
                            open.files_for = Some(query);
                            shell.search_rows(cx);
                        }
                    });
                }
            }));
        }
        if scope != SCOPE_FILES {
            self.search_symbols(query, generation, cx);
        }
        if scope_changed {
            self.search_rows(cx);
        }
    }

    pub(super) fn search_rows(&mut self, cx: &mut Context<Self>) {
        let Some(repo) = self.repo.clone() else {
            return;
        };
        let canonical = canonical_root(&repo, cx);
        let listing = !self.chrome.search.files.fresh;
        let list_error = self.chrome.search.files.error.clone();
        let Some(open) = self.chrome.search.open.as_mut() else {
            return;
        };
        let (query, scope, selected) = {
            let panel = open.panel.read(cx);
            (panel.query(cx), panel.scope(), panel.selected())
        };
        let shown_for = (query.clone(), scope);
        let previous = selected
            .filter(|_| open.shown_for.as_ref() == Some(&shown_for))
            .and_then(|at| open.hits.get(at).cloned());
        let files = match scope {
            SCOPE_SYMBOLS | SCOPE_ACTIONS => 0,
            SCOPE_FILES => SHOWN_MAX,
            _ => ALL_FILES_MAX,
        };
        let symbols = if scope == SCOPE_FILES || scope == SCOPE_ACTIONS {
            0
        } else {
            SHOWN_MAX
        };
        let actions = match scope {
            SCOPE_ACTIONS => SHOWN_MAX,
            SCOPE_ALL if !query.trim().is_empty() => ALL_ACTIONS_MAX,
            _ => 0,
        };
        let current_files: &[String] = match &open.files_for {
            Some(q) if *q == query => &open.files,
            _ => &[],
        };
        let mut hits: Vec<Hit> = current_files
            .iter()
            .take(files)
            .map(|f| Hit::File(f.clone()))
            .collect();
        hits.extend(open.actions.iter().take(actions).map(|&i| Hit::Action(i)));
        let found = open.symbols.for_query(&query).iter().take(symbols);
        hits.extend(found.map(|s| Hit::Symbol(s.clone())));
        hits.truncate(SHOWN_MAX);
        let rows = hits
            .iter()
            .map(|hit| match hit {
                Hit::File(rel) => file_row(rel),
                Hit::Symbol(s) => symbol_row(s, display_path(&repo, canonical.as_deref(), &s.path)),
                Hit::Action(i) => action_row(*i, &open.action_keys),
            })
            .collect();
        let note = match scope {
            SCOPE_ACTIONS => Some("No action matches.".into()),
            SCOPE_FILES if list_error.is_some() => list_error,
            SCOPE_FILES if listing => Some("Listing files…".into()),
            SCOPE_FILES => Some("No file matches.".into()),
            _ => open.symbols.note(&query),
        };
        let keep = previous.and_then(|p| hits.iter().position(|h| h.same(&p)));
        open.hits = hits;
        open.shown_for = Some(shown_for);
        open.preview.at = keep;
        open.panel
            .update(cx, |p, cx| p.set_rows_keep(rows, note, keep, cx));
    }

    pub(super) fn search_rows_current(&self, cx: &Context<Self>) -> bool {
        let Some(open) = self.chrome.search.open.as_ref() else {
            return false;
        };
        let panel = open.panel.read(cx);
        open.shown_for == Some((panel.query(cx), panel.scope()))
    }
}
