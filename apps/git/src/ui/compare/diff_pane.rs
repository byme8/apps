use std::path::PathBuf;
use std::time::Instant;

use gpui::{
    Context, Entity, FocusHandle, IntoElement, MouseButton, Pixels, Point, Render, SharedString,
    Subscription, Task, Window, div, prelude::*,
};
use ui_kit_gpui::diff_view::{DiffView, Side};
use ui_kit_gpui::inspect::InspectExt;
use ui_kit_gpui::text_field::TextField;
use ui_kit_gpui::theme::palette;

use super::diff_cache::{DiffCache, Key};
use super::diff_load::{self, ImagePair, Loaded, Source};
use super::diff_pane_edit::{PaneEvent, Pending};
use super::diff_save::Disk;
use super::diff_title::Title;
use crate::ui::keys::{FocusSearch, Refresh, SaveFile};
use crate::ui::lsp_hub::LspGlobal;
use crate::ui::wrap_pref;

pub(super) enum PaneState {
    Idle,
    Loading { since: Instant, held: bool },
    Ready,
    Note(SharedString),
}

pub struct FileDiffPane {
    pub repo: PathBuf,
    pub(super) view: Entity<DiffView>,
    pub(super) find: Entity<TextField>,
    pub(super) find_open: bool,
    pub(super) focus: FocusHandle,
    pub(super) state: PaneState,
    pub(super) title: Option<Title>,
    pub(super) image: Option<ImagePair>,
    pub(super) has_text: bool,
    pub(super) show_text: bool,
    pub(super) markdown: super::markdown_pane::MarkdownPreview,
    pub(super) generation: u64,
    pub(super) cite_hidden: Option<Point<Pixels>>,
    pub(super) started: Instant,
    pub(super) disk: Option<Disk>,
    pub(super) staged: bool,
    pub(super) pending: Option<Pending>,
    pub(super) save_note: Option<SharedString>,
    pub(super) highlight: Option<Task<()>>,
    pub(super) cache: DiffCache,
    pub(super) shown_stamp: Option<u64>,
    pub(super) same_file: bool,
    pub(super) shown_sources: Option<Pending>,
    pub(super) disk_changed: Option<u64>,
    pub(super) lsp: super::lsp_nav::LspNav,
    pub tabbed: bool,
    pub(super) _task: Option<Task<()>>,
    _subscriptions: Vec<Subscription>,
}

pub(super) const SPINNER_SIZE: f32 = 14.0;

impl FileDiffPane {
    pub fn new(repo: PathBuf, window: &mut Window, cx: &mut Context<Self>) -> Self {
        let view = cx.new(DiffView::new);
        let find = cx.new(|cx| {
            TextField::new(cx)
                .with_placeholder("Find in diff")
                .with_label("Find in diff")
        });
        let subscriptions = vec![
            cx.subscribe_in(&find, window, Self::on_find),
            cx.observe(&view, Self::on_view_changed),
            cx.subscribe(&view, Self::on_view_event),
            cx.observe_global::<LspGlobal>(Self::lsp_sync),
        ];
        Self {
            repo,
            view,
            find,
            find_open: false,
            focus: cx.focus_handle(),
            state: PaneState::Idle,
            title: None,
            image: None,
            has_text: false,
            show_text: false,
            markdown: Default::default(),
            generation: 0,
            cite_hidden: None,
            started: Instant::now(),
            disk: None,
            staged: false,
            pending: None,
            save_note: None,
            highlight: None,
            cache: DiffCache::default(),
            shown_stamp: None,
            same_file: false,
            shown_sources: None,
            disk_changed: None,
            lsp: Default::default(),
            tabbed: false,
            _task: None,
            _subscriptions: subscriptions,
        }
    }

    pub fn show(
        &mut self,
        old_rev: Option<String>,
        new_rev: String,
        path: String,
        old_path: Option<String>,
        cx: &mut Context<Self>,
    ) {
        let old = match old_rev {
            None => Source::Empty,
            Some(rev) => Source::Rev {
                rev,
                path: old_path.clone().unwrap_or_else(|| path.clone()),
            },
        };
        let new = Source::Rev {
            rev: new_rev,
            path: path.clone(),
        };
        self.load(old, new, Title::new(path, old_path, None), cx);
    }

    pub(super) fn load(&mut self, old: Source, new: Source, title: Title, cx: &mut Context<Self>) {
        if self.hold_for_unsaved(&old, &new, &title, cx) {
            return;
        }
        self.disk_changed = None;
        self.same_file = self.shows_text_of(&old, &new);
        self.shown_sources = Some(Pending {
            old: old.clone(),
            new: new.clone(),
            title: title.clone(),
        });
        self.staged = matches!(new, Source::Index(_));
        self.generation += 1;
        self.lsp_load_started(&old, &new, cx);
        let generation = self.generation;
        let repo = self.repo.clone();
        let path = title.path.clone();
        if self.same_file {
            let wrap = wrap_pref::wraps(&path, cx);
            self.view.update(cx, |v, cx| v.set_wrap(wrap, cx));
        }
        self.title = Some(title);
        let text_shown = self.text_shown();
        self.release_images(cx);
        let key = Key::new(&old, &new, &path);
        self.show_cached(&key, text_shown, cx);
        self._task = Some(cx.spawn(async move |this, cx| {
            let fetched = cx
                .background_spawn(async move { diff_load::load(&repo, &old, &new, &path) })
                .await;
            let _ = this.update(cx, |this, cx| this.revalidate(generation, key, fetched, cx));
        }));
        cx.notify();
    }

    pub(super) fn apply(&mut self, loaded: Loaded, cx: &mut Context<Self>) {
        self.state = match loaded {
            Loaded::Note(note) => PaneState::Note(note.into()),
            Loaded::Image { pair, text } => {
                self.has_text = text.is_some();
                self.show_text = false;
                self.image = Some(pair);
                if let Some(text) = text {
                    self.set_text(*text, cx);
                }
                PaneState::Ready
            }
            text => {
                self.set_text(text, cx);
                PaneState::Ready
            }
        };
        self.markdown_loaded(cx);
        self.lsp_sync(cx);
        cx.notify();
    }

    fn set_text(&mut self, loaded: Loaded, cx: &mut Context<Self>) {
        let Loaded::Text {
            prepared,
            old_roles,
            new_roles,
            disk,
        } = loaded
        else {
            return;
        };
        self.disk = disk;
        self.save_note = None;
        let title = self.title.as_ref();
        let wrap = title.is_some_and(|t| wrap_pref::wraps(&t.path, cx));
        self.view.update(cx, |v, cx| {
            v.set_wrap(wrap, cx);
            v.set_prepared(prepared, cx);
            v.set_editable(disk.is_some(), cx);
            v.set_spans(Side::Old, diff_load::spans(&old_roles), cx);
            v.set_spans(Side::New, diff_load::spans(&new_roles), cx);
            if !self.same_file {
                v.next_change(cx);
            }
        });
        self.lsp_loaded(cx);
    }

    pub(super) fn showing_image(&self) -> bool {
        self.image.is_some() && !self.show_text
    }
}

impl Render for FileDiffPane {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let header = self
            .title
            .is_some()
            .then(|| self.header(cx).inspect_as("diff header"));
        let lsp = self.lsp_overlay(window, cx);
        Self::lsp_actions(div().track_focus(&self.focus), cx)
            .on_action(cx.listener(|this, _: &FocusSearch, w, cx| this.open_find(w, cx)))
            .on_action(cx.listener(|this, _: &SaveFile, window, cx| {
                if this.save(cx) {
                    match this.title.as_ref().filter(|_| this.staged) {
                        Some(t) => cx.emit(PaneEvent::EditUnstaged(t.path.clone())),
                        None => window.dispatch_action(Box::new(Refresh), cx),
                    }
                } else if this.disk.is_none() {
                    cx.propagate();
                }
            }))
            .on_mouse_down(
                MouseButton::Middle,
                cx.listener(|this, e, w, cx| this.middle_click(e, w, cx)),
            )
            .size_full()
            .min_w_0()
            .min_h_0()
            .flex()
            .flex_col()
            .bg(palette().canvas)
            .children(header)
            .children(self.unsaved_bar(cx))
            .child(self.body(window, cx).inspect_as(self.body_label()))
            .children(self.cite_popup(cx))
            .children(lsp)
            .inspect_as("diff")
    }
}
