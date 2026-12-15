use std::collections::HashMap;
use std::path::PathBuf;

use gpui::{
    AnyElement, AppContext, Context, Focusable, InteractiveElement, Window, div, prelude::*, px,
};
use ui_kit_gpui::filter_list::{FilterItem, FilterList, FilterListEvent};
use ui_kit_gpui::inspect::InspectExt;
use ui_kit_gpui::theme::{palette, space};
use ui_kit_gpui::widgets::tip_surface;

use super::diff_pane::FileDiffPane;
use super::lsp_nav::{Results, Spot, relative};
use super::lsp_preview::Preview;
use crate::lsp::{Location, NavKind};
use crate::ui::lsp_hub::canonical_root;
use crate::ui::lsp_keys::{FindImplementations, FindUsages, GoBack, GoToDefinition};

const RESULTS_TOP: f32 = 40.0;
const RESULTS_WIDTH: f32 = 440.0;
const LINE_TEXT_MAX: usize = 160;

pub(super) fn what(kind: NavKind) -> &'static str {
    match kind {
        NavKind::Definition => "definition",
        NavKind::References => "usages",
        NavKind::Implementation => "implementations",
    }
}

pub(super) fn line_texts(found: &[Location]) -> Vec<String> {
    let mut cache: HashMap<PathBuf, Vec<String>> = HashMap::new();
    found
        .iter()
        .map(|loc| {
            let lines = cache.entry(loc.path.clone()).or_insert_with(|| {
                let text = std::fs::read_to_string(&loc.path).unwrap_or_default();
                text.lines().map(str::to_owned).collect()
            });
            let line = lines.get(loc.line as usize).map_or("", |l| l.trim());
            line.chars().take(LINE_TEXT_MAX).collect()
        })
        .collect()
}

impl FileDiffPane {
    pub(super) fn lsp_actions<E: InteractiveElement>(e: E, cx: &mut Context<Self>) -> E {
        e.on_action(
            cx.listener(|this, _: &GoToDefinition, _, cx| {
                this.lsp_at_caret(NavKind::Definition, cx)
            }),
        )
        .on_action(
            cx.listener(|this, _: &FindUsages, _, cx| this.lsp_at_caret(NavKind::References, cx)),
        )
        .on_action(cx.listener(|this, _: &FindImplementations, _, cx| {
            this.lsp_at_caret(NavKind::Implementation, cx)
        }))
        .on_action(cx.listener(|this, _: &GoBack, _, cx| this.lsp_back(cx)))
    }

    pub(super) fn lsp_show_results(
        &mut self,
        what: &str,
        from: Spot,
        found: Vec<Location>,
        lines: Vec<String>,
        cx: &mut Context<Self>,
    ) {
        let canonical = canonical_root(&self.repo, cx);
        let paths: Vec<String> = found
            .iter()
            .map(|loc| {
                relative(&self.repo, canonical.as_deref(), &loc.path)
                    .unwrap_or_else(|| loc.path.to_string_lossy().into_owned())
            })
            .collect();
        let items = paths
            .iter()
            .zip(&found)
            .enumerate()
            .map(|(i, (path, loc))| {
                let text = lines.get(i).cloned().unwrap_or_default();
                let label = format!("{path}:{}", loc.line + 1);
                FilterItem::new(label.clone())
                    .detail(text.clone())
                    .search(format!("{label} {text}"))
            })
            .collect();
        let placeholder = format!("{} {what}", found.len());
        let list = cx.new(|cx| {
            FilterList::new(placeholder, cx)
                .with_width(RESULTS_WIDTH)
                .with_empty("No result matches.")
                .with_items(items, cx)
        });
        let events = cx.subscribe(&list, |this, _, e: &FilterListEvent, cx| match *e {
            FilterListEvent::Chosen(i) => {
                if let Some(r) = this.lsp.results.take()
                    && let Some(loc) = r.found.get(i).cloned()
                {
                    this.lsp_go(r.from, loc, cx);
                }
            }
            FilterListEvent::Dismissed => {
                this.lsp.results = None;
                this.lsp.refocus = true;
                cx.notify();
            }
            FilterListEvent::Action(_) => {}
        });
        self.lsp.note = None;
        self.lsp.results = Some(Results {
            list,
            found,
            paths,
            from,
            focus: true,
            preview: Preview::default(),
            _events: events,
        });
        self.lsp_preview_watch(cx);
        cx.notify();
    }

    pub(super) fn lsp_overlay(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Vec<AnyElement> {
        let mut out = Vec::new();
        let preview = self.lsp_preview_panel(cx);
        if let Some(r) = self.lsp.results.as_mut() {
            if std::mem::take(&mut r.focus) {
                r.list.update(cx, |l, cx| l.focus(window, cx));
            }
            out.push(
                div()
                    .absolute()
                    .top(px(RESULTS_TOP))
                    .left_0()
                    .right_0()
                    .px(px(space::INSET_PAD))
                    .flex()
                    .items_start()
                    .justify_center()
                    .gap(px(space::ITEM_X))
                    .child(div().flex_none().child(r.list.clone()))
                    .children(preview)
                    .inspect_as("lsp results")
                    .into_any_element(),
            );
        } else if std::mem::take(&mut self.lsp.refocus) {
            let focus = self.view.read(cx).focus_handle(cx);
            window.focus(&focus, cx);
        }
        if let Some(note) = self.lsp.note.clone() {
            out.push(
                div()
                    .absolute()
                    .bottom(px(space::INSET_PAD))
                    .right(px(space::INSET_PAD))
                    .child(tip_surface().text_color(palette().text).child(note))
                    .inspect_as("lsp note")
                    .into_any_element(),
            );
        }
        out
    }
}
