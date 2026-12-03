use std::path::PathBuf;
use std::time::Instant;

use gpui::{
    AnyElement, Context, Entity, IntoElement, Render, SharedString, Subscription, Task, Window,
    div, prelude::*, px,
};
use ui_kit_gpui::diff_view::{DiffView, Side};
use ui_kit_gpui::spinner::spinner;
use ui_kit_gpui::text_field::{TextField, TextFieldEvent};
use ui_kit_gpui::theme::{palette, space};

use super::diff_load::{self, Loaded, Source};

pub(super) enum PaneState {
    Idle,
    Loading,
    Ready,
    Note(SharedString),
}

#[derive(Clone)]
pub(super) struct Title {
    pub path: String,
    pub old_path: Option<String>,
    pub caption: Option<SharedString>,
}

pub struct FileDiffPane {
    pub repo: PathBuf,
    pub(super) view: Entity<DiffView>,
    pub(super) find: Entity<TextField>,
    pub(super) state: PaneState,
    pub(super) title: Option<Title>,
    generation: u64,
    started: Instant,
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
            state: PaneState::Idle,
            title: None,
            generation: 0,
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
        self.load(
            old,
            new,
            Title {
                path,
                old_path,
                caption: None,
            },
            cx,
        );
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
        self.load(
            old,
            new,
            Title {
                path,
                old_path,
                caption,
            },
            cx,
        );
    }

    pub(super) fn load(&mut self, old: Source, new: Source, title: Title, cx: &mut Context<Self>) {
        self.generation += 1;
        let generation = self.generation;
        let repo = self.repo.clone();
        let path = title.path.clone();
        self.title = Some(title);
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
        self.state = PaneState::Note(note.into());
        self._task = None;
        cx.notify();
    }

    pub fn clear(&mut self, cx: &mut Context<Self>) {
        self.generation += 1;
        self.state = PaneState::Idle;
        self.title = None;
        self._task = None;
        cx.notify();
    }

    fn apply(&mut self, generation: u64, loaded: Loaded, cx: &mut Context<Self>) {
        if generation != self.generation {
            return;
        }
        match loaded {
            Loaded::Note(note) => self.state = PaneState::Note(note.into()),
            Loaded::Text {
                prepared,
                old_roles,
                new_roles,
            } => {
                self.view.update(cx, |v, cx| {
                    v.set_prepared(prepared, cx);
                    v.set_spans(Side::Old, diff_load::spans(&old_roles), cx);
                    v.set_spans(Side::New, diff_load::spans(&new_roles), cx);
                    v.next_change(cx);
                });
                self.state = PaneState::Ready;
            }
        }
        cx.notify();
    }

    fn on_find(
        &mut self,
        field: &Entity<TextField>,
        event: &TextFieldEvent,
        _: &mut Window,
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
                self.view.update(cx, |v, cx| {
                    v.set_query("", cx);
                });
            }
        }
        cx.notify();
    }

    fn body(&self, window: &mut Window) -> AnyElement {
        let p = palette();
        let centered = || {
            div()
                .flex_1()
                .min_h_0()
                .flex()
                .items_center()
                .justify_center()
                .text_color(p.text_dim)
        };
        match &self.state {
            PaneState::Idle => centered()
                .child("Select a file to see its changes.")
                .into_any_element(),
            PaneState::Loading => {
                window.request_animation_frame();
                let now = self.started.elapsed().as_secs_f64();
                centered()
                    .child(spinner(now, SPINNER_SIZE, p.text_dim))
                    .into_any_element()
            }
            PaneState::Note(note) => centered()
                .px(px(space::INSET_PAD))
                .child(note.clone())
                .into_any_element(),
            PaneState::Ready => div()
                .flex_1()
                .min_h_0()
                .min_w_0()
                .child(self.view.clone())
                .into_any_element(),
        }
    }
}

impl Render for FileDiffPane {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let header = self.title.is_some().then(|| self.header(cx));
        div()
            .size_full()
            .min_w_0()
            .min_h_0()
            .flex()
            .flex_col()
            .bg(palette().canvas)
            .children(header)
            .child(self.body(window))
    }
}
