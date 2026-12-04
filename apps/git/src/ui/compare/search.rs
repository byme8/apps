use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Duration;

use gpui::{AppContext, Context, Entity, ListState, Subscription, Task, Window};
use ui_kit_gpui::text_field::{TextField, TextFieldEvent};

use crate::git::record::Commit;
use crate::git::search::{Pickaxe, search_changes};

use super::load::Slot;
use super::view::{CompareView, Focus, list_state};

const DEBOUNCE: Duration = Duration::from_millis(250);

pub(super) struct Search {
    pub field: Entity<TextField>,
    pub regex: bool,
    pub query: String,
    pub results: Slot<Vec<Commit>>,
    pub list: ListState,
    cancel: Arc<AtomicBool>,
    task: Option<Task<()>>,
    _events: Subscription,
}

impl Search {
    pub fn new(window: &mut Window, cx: &mut Context<CompareView>) -> Self {
        let field = cx.new(|cx| {
            TextField::new(cx)
                .with_placeholder("Search in changes")
                .with_label("Search in changes")
        });
        let events = cx.subscribe_in(&field, window, CompareView::on_search_event);
        Self {
            field,
            regex: false,
            query: String::new(),
            results: Slot::Ready(Vec::new()),
            list: list_state(),
            cancel: Arc::new(AtomicBool::new(false)),
            task: None,
            _events: events,
        }
    }

    pub fn active(&self) -> bool {
        !self.query.is_empty()
    }
}

impl CompareView {
    pub fn focus_search(&self, window: &mut Window, cx: &mut Context<Self>) {
        self.search.field.update(cx, |f, cx| {
            f.focus(window, cx);
            f.select_all(cx);
        });
    }

    fn on_search_event(
        &mut self,
        field: &Entity<TextField>,
        event: &TextFieldEvent,
        _: &mut Window,
        cx: &mut Context<Self>,
    ) {
        match event {
            TextFieldEvent::Changed => {}
            TextFieldEvent::Submit => {}
            TextFieldEvent::Cancel => field.update(cx, |f, cx| f.set_text("", cx)),
        }
        let query = field.read(cx).text().to_string();
        if query != self.search.query || *event == TextFieldEvent::Submit {
            self.search.query = query;
            self.focus = match (self.search.active(), self.focus) {
                (true, Focus::A | Focus::B) => Focus::Found,
                (false, Focus::Found) => Focus::A,
                (_, focus) => focus,
            };
            self.restart_search(cx);
        }
    }

    pub(super) fn set_search_regex(&mut self, regex: bool, cx: &mut Context<Self>) {
        self.search.regex = regex;
        self.restart_search(cx);
    }

    pub(super) fn restart_search(&mut self, cx: &mut Context<Self>) {
        self.search.cancel.store(true, Ordering::Relaxed);
        self.search.task = None;
        self.search.list.reset(0);
        let (Some((a, b)), false) = (self.refs.clone(), self.search.query.is_empty()) else {
            self.search.results = Slot::Ready(Vec::new());
            cx.notify();
            return;
        };
        let cancel = Arc::new(AtomicBool::new(false));
        self.search.cancel = cancel.clone();
        self.search.results = Slot::Loading;
        let (repo, pattern) = (self.repo.clone(), self.search.query.clone());
        let mode = if self.search.regex {
            Pickaxe::Regex
        } else {
            Pickaxe::Text
        };
        self.search.task = Some(cx.spawn(async move |this, cx| {
            cx.background_executor().timer(DEBOUNCE).await;
            let flag = cancel.clone();
            let found = cx
                .background_spawn(async move {
                    let range = format!("{a}...{b}");
                    search_changes(&repo, &range, &pattern, mode, &flag).map_err(|e| e.message)
                })
                .await;
            let _ = this.update(cx, |this, cx| {
                if cancel.load(Ordering::Relaxed) {
                    return;
                }
                this.search.results = match found {
                    Ok((commits, _)) => Slot::Ready(commits),
                    Err(e) => Slot::Failed(e),
                };
                let count = this.search.results.ready().map_or(0, Vec::len);
                this.search.list.reset(count);
                cx.notify();
            });
        }));
        cx.notify();
    }
}
