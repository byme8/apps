use std::path::PathBuf;

use gpui::{AnyElement, AppContext, Context, Window, div, prelude::*, px};
use ui_kit_gpui::filter_list::PANEL_PAD;
use ui_kit_gpui::inspect::InspectExt;
use ui_kit_gpui::search_panel::search_modal;
use ui_kit_gpui::theme::{self, palette, space};

use super::changes::LeftMode;
use super::compare::{FileText, Preview, file_excerpt, note};
use super::lsp_hub::{canonical_root, hub_for};
use super::search_everywhere::Hit;
use super::search_results::display_path;
use super::shell::Shell;
use crate::lsp::Symbol;

const PREVIEW_LINES: usize = 40;
const CONTEXT_LINES: usize = 12;

fn slot(shell: &mut Shell) -> Option<&mut Preview> {
    shell.chrome.search.open.as_mut().map(|o| &mut o.preview)
}

fn target(hit: &Hit, text: Option<&FileText>) -> (u32, usize) {
    match hit {
        Hit::File(_) | Hit::Action(_) => (0, 0),
        Hit::Symbol(s) => {
            let line = s.line.unwrap_or(0);
            let text = text.and_then(|t| t.lines.get(line as usize));
            (line, text.map_or(0, |t| s.offset_in(t)))
        }
    }
}

fn landing(symbol: &Symbol) -> (u32, usize) {
    let line = symbol.line.unwrap_or(0);
    let text = std::fs::read_to_string(&symbol.path).ok();
    let found = text.as_deref().and_then(|t| t.lines().nth(line as usize));
    (line, found.map_or(0, |l| symbol.offset_in(l)))
}

impl Shell {
    fn hit_path(&self, hit: &Hit) -> Option<PathBuf> {
        match hit {
            Hit::File(rel) => Some(self.repo.as_ref()?.join(rel)),
            Hit::Symbol(s) => Some(s.path.clone()),
            Hit::Action(_) => None,
        }
    }

    pub(super) fn search_highlight(&mut self, at: Option<usize>, cx: &mut Context<Self>) {
        let hit = at.and_then(|i| self.chrome.search.open.as_ref()?.hits.get(i).cloned());
        let path = hit.as_ref().and_then(|h| self.hit_path(h));
        let live = self.repo.as_ref().and_then(|r| hub_for(r, cx));
        let Some(open) = self.chrome.search.open.as_mut() else {
            return;
        };
        open.preview.at = at;
        cx.notify();
        if let Some(path) = path {
            open.preview.load(path, slot, cx);
        }
        let (Some(Hit::Symbol(symbol)), Some(live)) = (hit, live) else {
            return;
        };
        if !symbol.needs_resolve() {
            return;
        }
        let resolving = live.hub.resolve_symbol(symbol);
        open._resolve = Some(cx.spawn(async move |this, cx| {
            let resolved = resolving.await;
            let _ = this.update(cx, |shell, cx| {
                shell.store_resolved(&resolved);
                cx.notify();
            });
        }));
    }

    fn store_resolved(&mut self, resolved: &Symbol) {
        let Some(open) = self.chrome.search.open.as_mut() else {
            return;
        };
        open.symbols.store_resolved(resolved);
        for hit in &mut open.hits {
            if let Hit::Symbol(s) = hit
                && s.same(resolved)
            {
                *s = resolved.clone();
            }
        }
    }

    pub(super) fn search_choose(&mut self, at: usize, window: &mut Window, cx: &mut Context<Self>) {
        if !self.search_rows_current(cx) {
            return;
        }
        let live = self.repo.as_ref().and_then(|r| hub_for(r, cx));
        let Some(open) = self.chrome.search.open.as_mut() else {
            return;
        };
        let Some(hit) = open.hits.get(at).cloned() else {
            return;
        };
        if let Hit::Action(i) = hit {
            return self.run_app_action(i, window, cx);
        }
        if let Hit::Symbol(symbol) = &hit
            && (symbol.needs_resolve() || !open.preview.cache.contains_key(&symbol.path))
        {
            let resolving = live.map(|l| l.hub.resolve_symbol(symbol.clone()));
            let symbol = symbol.clone();
            open._choose = Some(cx.spawn_in(window, async move |this, cx| {
                let symbol = match resolving {
                    Some(resolving) => resolving.await,
                    None => symbol,
                };
                let landing = cx
                    .background_spawn({
                        let symbol = symbol.clone();
                        async move { landing(&symbol) }
                    })
                    .await;
                let _ = this.update_in(cx, |shell, window, cx| {
                    shell.store_resolved(&symbol);
                    shell.search_land(symbol.path, landing, window, cx);
                });
            }));
            return;
        }
        let Some(path) = self.hit_path(&hit) else {
            return;
        };
        let cached = self
            .chrome
            .search
            .open
            .as_ref()
            .and_then(|o| o.preview.cache.get(&path));
        let at = target(&hit, cached);
        self.search_land(path, at, window, cx);
    }

    fn search_land(
        &mut self,
        path: PathBuf,
        (line, offset): (u32, usize),
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if self.chrome.search.open.is_none() {
            return;
        }
        self.chrome.search.open = None;
        if !self.changes.mode.in_work() {
            self.set_left_mode(LeftMode::Files, window, cx);
        }
        let Some(rel) = self.repo_relative(&path) else {
            return;
        };
        self.open_tab_at(rel, line, offset, cx);
    }

    pub fn search_overlay(&mut self, cx: &mut Context<Self>) -> Option<AnyElement> {
        let open = self.chrome.search.open.as_ref()?;
        let preview = self.search_preview(cx);
        Some(
            div()
                .id("search-catcher")
                .absolute()
                .inset_0()
                .occlude()
                .child(search_modal(&open.panel, preview))
                .inspect_as("search everywhere")
                .into_any_element(),
        )
    }

    fn search_preview(&self, cx: &Context<Self>) -> AnyElement {
        let p = palette();
        let open = self.chrome.search.open.as_ref();
        let hit = open.and_then(|o| o.hits.get(o.preview.at?));
        let (Some(open), Some(hit), Some(repo)) = (open, hit, self.repo.as_ref()) else {
            return div().into_any_element();
        };
        let Some(path) = self.hit_path(hit) else {
            return div().into_any_element();
        };
        let text = open.preview.cache.get(&path);
        let (line, offset) = target(hit, text);
        let shown = display_path(repo, canonical_root(repo, cx).as_deref(), &path);
        let body = match (text, hit) {
            (None, _) => note("Loading…"),
            (Some(f), _) if f.lines.is_empty() => note("This file is empty or could not be read."),
            (Some(f), Hit::File(_) | Hit::Action(_)) => file_excerpt(f, 0, PREVIEW_LINES, None, cx),
            (Some(f), Hit::Symbol(_)) => {
                let start = (line as usize).saturating_sub(CONTEXT_LINES);
                let target = Some((line as usize, offset));
                file_excerpt(f, start, start + PREVIEW_LINES, target, cx)
            }
        };
        let title = match hit {
            Hit::File(_) | Hit::Action(_) => shown,
            Hit::Symbol(_) => format!("{shown}:{}", line + 1),
        };
        div()
            .flex()
            .flex_col()
            .size_full()
            .min_w_0()
            .gap(px(PANEL_PAD))
            .child(
                div()
                    .flex_none()
                    .px(px(space::ITEM_X))
                    .pb(px(PANEL_PAD))
                    .border_b(px(theme::stroke::HAIRLINE))
                    .border_color(p.line)
                    .truncate()
                    .font_weight(theme::STRONG)
                    .text_color(p.text_strong)
                    .child(title),
            )
            .child(div().flex_1().min_h_0().overflow_hidden().child(body))
            .inspect_as("search preview")
            .into_any_element()
    }
}
