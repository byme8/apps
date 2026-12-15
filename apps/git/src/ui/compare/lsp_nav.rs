use std::path::{Path, PathBuf};
use std::sync::{Arc, Weak};
use std::time::Duration;

use gpui::{AppContext, Context, Entity, SharedString, Subscription, Task};
use ui_kit_gpui::diff_view::{Pos, Side};
use ui_kit_gpui::filter_list::FilterList;

use super::diff_load::Source;
use super::diff_pane::{FileDiffPane, PaneState};
use super::diff_pane_edit::Pending;
use super::lsp_jump::Jump;
use super::lsp_preview::Preview;
use super::lsp_view::{line_texts, what};
use crate::lsp::{Hub, Location, NavKind, ServerKind};
use crate::ui::lsp_hub::hub_for;

const NOTE_TIME: Duration = Duration::from_secs(4);

#[derive(Clone)]
pub(super) struct Spot {
    pub sources: Pending,
    pub side: Side,
    pub pos: Pos,
}

pub(super) struct Results {
    pub list: Entity<FilterList>,
    pub found: Vec<Location>,
    pub paths: Vec<String>,
    pub from: Spot,
    pub focus: bool,
    pub preview: Preview,
    pub _events: Subscription,
}

struct Opened {
    hub_id: u64,
    hub: Weak<Hub>,
    path: PathBuf,
}

#[derive(Default)]
pub struct LspNav {
    pub(super) text: Option<(Side, PathBuf)>,
    pub(super) staged_differs: bool,
    pub(super) staged_check: Option<Task<()>>,
    owner: Option<u64>,
    opened: Option<Opened>,
    pub(super) jump: Option<Jump>,
    pub(super) reveal: Option<(u64, Side, Pos)>,
    pub(super) back: Vec<Spot>,
    pub(super) seq: u64,
    edits: u64,
    pub(super) _request: Option<Task<()>>,
    pub(super) note: Option<SharedString>,
    _note_timer: Option<Task<()>>,
    pub(super) results: Option<Results>,
    pub(super) refocus: bool,
}

impl Drop for LspNav {
    fn drop(&mut self) {
        let hub = self.opened.as_ref().and_then(|o| o.hub.upgrade());
        if let (Some(owner), Some(hub)) = (self.owner, hub) {
            hub.close_owner(owner);
        }
    }
}

pub(super) fn relative(repo: &Path, canonical: Option<&Path>, path: &Path) -> Option<String> {
    let rel = path
        .strip_prefix(repo)
        .ok()
        .or_else(|| path.strip_prefix(canonical?).ok())?;
    Some(rel.to_string_lossy().replace('\\', "/"))
}

impl FileDiffPane {
    fn work_side(&self) -> Option<(Side, PathBuf)> {
        let sources = self.shown_sources.as_ref()?;
        match (&sources.old, &sources.new) {
            (_, Source::Work(p)) => Some((Side::New, self.repo.join(p))),
            (Source::Work(p), _) => Some((Side::Old, self.repo.join(p))),
            _ => None,
        }
    }

    fn side_text(&self, side: Side, cx: &Context<Self>) -> String {
        self.view.read(cx).side_lines(side).join("\n")
    }

    pub(super) fn lsp_loaded(&mut self, cx: &mut Context<Self>) {
        self.lsp.text = self.work_side();
        match self.lsp.reveal {
            Some((generation, side, pos)) if generation == self.generation => {
                self.view
                    .update(cx, |v, cx| v.reveal(side, pos.line, pos.offset, cx));
            }
            _ => self.lsp.reveal = None,
        }
        let Some((side, path)) = self.lsp.text.clone() else {
            self.lsp_sync(cx);
            return self.lsp_check_staged(cx);
        };
        if let (Some(o), Some(live), Some(owner)) =
            (&self.lsp.opened, hub_for(&self.repo, cx), self.lsp.owner)
            && o.path == path
            && o.hub_id == live.id
        {
            live.hub.change(owner, &path, self.side_text(side, cx));
        }
        self.lsp_sync(cx);
    }

    pub(super) fn lsp_sync(&mut self, cx: &mut Context<Self>) {
        let live = hub_for(&self.repo, cx);
        let showing = !matches!(self.state, PaneState::Idle | PaneState::Note(_));
        let want = live
            .as_ref()
            .zip(self.lsp.text.clone())
            .and_then(|(h, (side, p))| {
                ServerKind::for_path(&p)?;
                showing.then_some((h.id, side, p))
            });
        let same = match (&want, &self.lsp.opened) {
            (Some((id, _, p)), Some(o)) => *id == o.hub_id && *p == o.path,
            (None, None) => true,
            _ => false,
        };
        if same {
            return;
        }
        let owner = *self.lsp.owner.get_or_insert_with(Hub::new_owner);
        if let (Some(h), Some(o)) = (&live, &self.lsp.opened)
            && o.hub_id == h.id
        {
            h.hub.close(owner, &o.path);
        }
        self.lsp.opened = match (live, want) {
            (Some(h), Some((id, side, path))) => {
                h.hub.open(owner, &path, self.side_text(side, cx));
                Some(Opened {
                    hub_id: id,
                    hub: Arc::downgrade(&h.hub),
                    path,
                })
            }
            _ => None,
        };
    }

    pub(super) fn lsp_edited(&mut self, text: String, cx: &mut Context<Self>) {
        self.lsp.edits += 1;
        if let (Some(o), Some(live), Some(owner)) =
            (&self.lsp.opened, hub_for(&self.repo, cx), self.lsp.owner)
            && o.hub_id == live.id
        {
            live.hub.change(owner, &o.path, text);
        }
    }

    pub(super) fn lsp_note(&mut self, note: impl Into<SharedString>, cx: &mut Context<Self>) {
        self.lsp.note = Some(note.into());
        self.lsp._note_timer = Some(cx.spawn(async move |this, cx| {
            cx.background_executor().timer(NOTE_TIME).await;
            let _ = this.update(cx, |this, cx| {
                this.lsp.note = None;
                cx.notify();
            });
        }));
        cx.notify();
    }

    fn lsp_note_until_done(&mut self, note: String, cx: &mut Context<Self>) {
        self.lsp.note = Some(note.into());
        self.lsp._note_timer = None;
        cx.notify();
    }

    pub(super) fn lsp_at_caret(&mut self, kind: NavKind, cx: &mut Context<Self>) {
        match self.view.read(cx).caret() {
            Some((side, pos)) => self.lsp_request(kind, side, pos, cx),
            None => self.lsp_note("Click on a symbol in the working-tree file first.", cx),
        }
    }

    pub(super) fn lsp_request(
        &mut self,
        kind: NavKind,
        side: Side,
        pos: Pos,
        cx: &mut Context<Self>,
    ) {
        self.lsp.results = None;
        let Some(live) = hub_for(&self.repo, cx) else {
            return self.lsp_note("Turn on LSP in the title bar to navigate.", cx);
        };
        let Some((work, path)) = self.lsp.text.clone() else {
            if self.lsp.staged_differs {
                return self.lsp_note("This staged version differs from the file on disk; open its unstaged change to navigate.", cx);
            }
            return self.lsp_note(
                "This pane shows no working-tree file, so there is nothing to navigate.",
                cx,
            );
        };
        if side != work {
            return self.lsp_note("This side is not the working-tree file; navigation works on the working-tree side only.", cx);
        }
        if ServerKind::for_path(&path).is_none() {
            return self.lsp_note("No language server handles this file type.", cx);
        }
        let Some(sources) = self.shown_sources.clone() else {
            return;
        };
        self.lsp_sync(cx);
        let future = live.hub.nav(kind, &path, pos.line, pos.offset);
        self.lsp.seq += 1;
        let (seq, generation, edits) = (self.lsp.seq, self.generation, self.lsp.edits);
        let from = Spot { sources, side, pos };
        self.lsp_note_until_done(format!("Finding {}…", what(kind)), cx);
        self.lsp._request = Some(cx.spawn(async move |this, cx| {
            let found = future.await;
            let lines = match &found {
                Ok(f) if f.len() > 1 => {
                    let f = f.clone();
                    cx.background_spawn(async move { line_texts(&f) }).await
                }
                _ => Vec::new(),
            };
            let _ = this.update(cx, |this, cx| {
                if this.lsp.seq != seq {
                    return;
                }
                if this.generation != generation || this.lsp.edits != edits {
                    let note = format!("The file changed while finding {}; try again.", what(kind));
                    return this.lsp_note(note, cx);
                }
                match found {
                    Err(e) => this.lsp_note(format!("Finding {} failed: {e}", what(kind)), cx),
                    Ok(found) if found.is_empty() => {
                        this.lsp_note(format!("No {} found.", what(kind)), cx)
                    }
                    Ok(mut found) if found.len() == 1 => this.lsp_go(from, found.remove(0), cx),
                    Ok(found) => this.lsp_show_results(what(kind), from, found, lines, cx),
                }
            });
        }));
    }
}
