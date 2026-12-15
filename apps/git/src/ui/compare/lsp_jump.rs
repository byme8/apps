use std::path::Path;

use gpui::Context;
use ui_kit_gpui::diff_view::{DiffMode, Pos, Side};

use super::diff_load::Source;
use super::diff_pane::{FileDiffPane, PaneState};
use super::diff_pane_edit::{PaneEvent, Pending};
use super::diff_title::Title;
use super::lsp_nav::{Spot, relative};
use crate::lsp::Location;
use crate::ui::lsp_hub::canonical_root;

pub(super) struct Jump {
    old: Source,
    new: Source,
    side: Side,
    pos: Pos,
    push: Option<Spot>,
    pop: bool,
}

impl FileDiffPane {
    pub(super) fn lsp_go(&mut self, from: Spot, loc: Location, cx: &mut Context<Self>) {
        self.lsp.results = None;
        self.lsp.note = None;
        self.lsp.refocus = true;
        let pos = Pos {
            line: loc.line,
            offset: loc.offset,
        };
        if let Some((side, p)) = self.lsp.text.clone()
            && p == loc.path
        {
            self.lsp.back.push(from);
            self.view
                .update(cx, |v, cx| v.reveal(side, pos.line, pos.offset, cx));
            return cx.notify();
        }
        let canonical = canonical_root(&self.repo, cx);
        let rel = relative(&self.repo, canonical.as_deref(), &loc.path);
        if let (true, Some(path)) = (self.tabbed, rel.clone()) {
            let (line, offset) = (pos.line, pos.offset);
            return cx.emit(PaneEvent::Open { path, line, offset });
        }
        let sources = match rel {
            Some(rel) => Pending {
                old: Source::Index(rel.clone()),
                new: Source::Work(rel.clone()),
                title: Title::new(rel, None, Some("Index → working tree".into())),
            },
            None => {
                let abs = loc.path.to_string_lossy().into_owned();
                Pending {
                    old: Source::Work(abs.clone()),
                    new: Source::Work(abs.clone()),
                    title: Title::new(
                        abs,
                        None,
                        Some("Working tree, outside the repository".into()),
                    ),
                }
            }
        };
        self.show_at(sources, Side::New, pos, Some(from), false, cx);
    }

    pub fn open_at(&mut self, path: &Path, line: u32, offset: usize, cx: &mut Context<Self>) {
        self.view.update(cx, |v, cx| {
            v.set_mode(DiffMode::Unified, cx);
            v.set_collapse(false, cx);
            v.set_contents(true, cx);
        });
        self.lsp.refocus = true;
        let canonical = canonical_root(&self.repo, cx);
        let shown = relative(&self.repo, canonical.as_deref(), path)
            .unwrap_or_else(|| path.to_string_lossy().into_owned());
        let source = Source::Work(shown.clone());
        let showing = self
            .shown_sources
            .as_ref()
            .is_some_and(|s| s.old == source && s.new == source);
        if showing && self.lsp.jump.is_none() && matches!(self.state, PaneState::Ready) {
            self.view
                .update(cx, |v, cx| v.reveal(Side::New, line, offset, cx));
            return cx.notify();
        }
        let sources = Pending {
            old: source.clone(),
            new: source,
            title: Title::new(shown, None, Some("Working tree".into())),
        };
        self.show_at(sources, Side::New, Pos { line, offset }, None, false, cx);
    }

    fn show_at(
        &mut self,
        sources: Pending,
        side: Side,
        pos: Pos,
        push: Option<Spot>,
        pop: bool,
        cx: &mut Context<Self>,
    ) {
        self.lsp.jump = Some(Jump {
            old: sources.old.clone(),
            new: sources.new.clone(),
            side,
            pos,
            push,
            pop,
        });
        self.load(sources.old, sources.new, sources.title, cx);
    }

    pub(super) fn lsp_load_started(&mut self, old: &Source, new: &Source, cx: &mut Context<Self>) {
        let Some(jump) = self.lsp.jump.take() else {
            return;
        };
        if jump.old != *old || jump.new != *new {
            return;
        }
        if jump.pop {
            self.lsp.back.pop();
        }
        self.lsp.back.extend(jump.push);
        self.lsp.reveal = Some((self.generation, jump.side, jump.pos));
        cx.notify();
    }

    pub(super) fn lsp_drop_jump(&mut self) {
        self.lsp.jump = None;
    }

    pub(super) fn lsp_back(&mut self, cx: &mut Context<Self>) {
        self.lsp.results = None;
        self.lsp.note = None;
        self.lsp._request = None;
        self.lsp.seq += 1;
        let Some(spot) = self.lsp.back.last().cloned() else {
            if self.tabbed {
                return cx.emit(PaneEvent::Back);
            }
            return self.lsp_note("There is no earlier location to go back to.", cx);
        };
        self.lsp.refocus = true;
        let current = self
            .shown_sources
            .as_ref()
            .is_some_and(|s| s.old == spot.sources.old && s.new == spot.sources.new);
        if current {
            self.lsp.back.pop();
            let (side, pos) = (spot.side, spot.pos);
            self.view
                .update(cx, |v, cx| v.reveal(side, pos.line, pos.offset, cx));
            return cx.notify();
        }
        self.show_at(spot.sources, spot.side, spot.pos, None, true, cx);
    }
}
