use std::path::PathBuf;
use std::time::Instant;

use gpui::{
    Context, Entity, FocusHandle, IntoElement, MouseButton, Pixels, Point, Render, SharedString,
    Subscription, Task, Window, div, prelude::*,
};
use ui_kit_gpui::diff_view::{DiffView, Side};
use ui_kit_gpui::inspect::InspectExt;
use ui_kit_gpui::text_field::{TextField, TextFieldEvent};
use ui_kit_gpui::theme::palette;

use super::diff_load::{self, ImagePair, Loaded, Source};
use super::diff_title::Title;
use crate::ui::keys::FocusSearch;

pub(super) enum PaneState {
    Idle,
    Loading,
    Ready,
    Note(SharedString),
}

pub struct FileDiffPane {
    pub repo: PathBuf,
    pub(super) view: Entity<DiffView>,
    pub(super) find: Entity<TextField>,
    pub(super) find_open: bool,
    focus: FocusHandle,
    pub(super) state: PaneState,
    pub(super) title: Option<Title>,
    pub(super) image: Option<ImagePair>,
    pub(super) has_text: bool,
    pub(super) show_text: bool,
    generation: u64,
    pub(super) cite_hidden: Option<Point<Pixels>>,
    pub(super) started: Instant,
    _task: Option<Task<()>>,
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
            cx.observe(&view, |_, _, cx| cx.notify()),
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
            generation: 0,
            cite_hidden: None,
            started: Instant::now(),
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

    pub fn show_sources(
        &mut self,
        old: Source,
        new: Source,
        path: String,
        old_path: Option<String>,
        caption: &str,
        cx: &mut Context<Self>,
    ) {
        let caption = Some(SharedString::from(caption.to_string()));
        self.load(old, new, Title::new(path, old_path, caption), cx);
    }

    pub(super) fn load(&mut self, old: Source, new: Source, title: Title, cx: &mut Context<Self>) {
        self.generation += 1;
        let generation = self.generation;
        let repo = self.repo.clone();
        let path = title.path.clone();
        self.title = Some(title);
        self.release_images(cx);
        self.state = PaneState::Loading;
        self._task = Some(cx.spawn(async move |this, cx| {
            let loaded = cx
                .background_spawn(async move { diff_load::load(&repo, &old, &new, &path) })
                .await;
            let _ = this.update(cx, |this, cx| this.apply(generation, loaded, cx));
        }));
        cx.notify();
    }

    pub(super) fn note(&mut self, title: Title, note: String, cx: &mut Context<Self>) {
        self.generation += 1;
        self.title = Some(title);
        self.release_images(cx);
        self.state = PaneState::Note(note.into());
        self._task = None;
        cx.notify();
    }

    pub fn clear(&mut self, cx: &mut Context<Self>) {
        self.generation += 1;
        self.state = PaneState::Idle;
        self.title = None;
        self.release_images(cx);
        self._task = None;
        cx.notify();
    }

    fn apply(&mut self, generation: u64, loaded: Loaded, cx: &mut Context<Self>) {
        if generation != self.generation {
            return;
        }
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
        cx.notify();
    }

    fn set_text(&mut self, loaded: Loaded, cx: &mut Context<Self>) {
        let Loaded::Text {
            prepared,
            old_roles,
            new_roles,
        } = loaded
        else {
            return;
        };
        self.view.update(cx, |v, cx| {
            v.set_prepared(prepared, cx);
            v.set_spans(Side::Old, diff_load::spans(&old_roles), cx);
            v.set_spans(Side::New, diff_load::spans(&new_roles), cx);
            v.next_change(cx);
        });
    }

    pub(super) fn showing_image(&self) -> bool {
        self.image.is_some() && !self.show_text
    }

    fn on_find(
        &mut self,
        field: &Entity<TextField>,
        event: &TextFieldEvent,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        match event {
            TextFieldEvent::Changed => {
                let query = field.read(cx).text().to_string();
                self.view.update(cx, |v, cx| {
                    v.set_query(&query, cx);
                    v.next_match(cx);
                });
            }
            TextFieldEvent::Submit => self.view.update(cx, |v, cx| {
                v.next_match(cx);
            }),
            TextFieldEvent::Cancel => {
                field.update(cx, |f, cx| f.set_text("", cx));
                self.find_open = false;
                self.view.update(cx, |v, cx| v.set_query("", cx));
                window.focus(&self.focus, cx);
            }
        }
        cx.notify();
    }
}

impl Render for FileDiffPane {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let header = self
            .title
            .is_some()
            .then(|| self.header(cx).inspect_as("diff header"));
        let image = matches!(self.state, PaneState::Ready) && self.showing_image();
        let body = if image { "image preview" } else { "diff body" };
        div()
            .track_focus(&self.focus)
            .on_action(cx.listener(|this, _: &FocusSearch, w, cx| this.open_find(w, cx)))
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
            .child(self.body(window).inspect_as(body))
            .children(self.cite_popup(cx))
            .inspect_as("diff")
    }
}
