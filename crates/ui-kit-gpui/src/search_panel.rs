use gpui::{
    App, AppContext, Context, Entity, EventEmitter, KeyBinding, ScrollHandle, SharedString,
    Subscription, Window, actions,
};

use crate::selection::Glide;
use crate::text_field::{TextField, TextFieldEvent};

pub use crate::search_panel_view::search_modal;

pub const KEY_CONTEXT: &str = "UiKitSearchPanel";
pub const TOP: f32 = 72.0;
pub const LIST_WIDTH: f32 = 420.0;
pub const PREVIEW_WIDTH: f32 = 620.0;
pub const HEIGHT: f32 = 480.0;

actions!(
    ui_kit_search_panel,
    [NextScope, PrevScope, SelectNext, SelectPrev]
);

pub fn bind_keys(cx: &mut App) {
    cx.bind_keys([
        KeyBinding::new("tab", NextScope, Some(KEY_CONTEXT)),
        KeyBinding::new("shift-tab", PrevScope, Some(KEY_CONTEXT)),
        KeyBinding::new("down", SelectNext, Some(KEY_CONTEXT)),
        KeyBinding::new("up", SelectPrev, Some(KEY_CONTEXT)),
    ]);
}

#[derive(Clone, Debug, Default)]
pub struct SearchRow {
    pub(crate) label: SharedString,
    pub(crate) detail: Option<SharedString>,
    pub(crate) trailing: Option<SharedString>,
}

impl SearchRow {
    pub fn new(label: impl Into<SharedString>) -> Self {
        SearchRow {
            label: label.into(),
            ..SearchRow::default()
        }
    }

    pub fn detail(mut self, detail: impl Into<SharedString>) -> Self {
        self.detail = Some(detail.into());
        self
    }

    pub fn trailing(mut self, trailing: impl Into<SharedString>) -> Self {
        self.trailing = Some(trailing.into());
        self
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SearchPanelEvent {
    Query,
    Scope(usize),
    Highlight(Option<usize>),
    Chosen(usize),
    Dismissed,
}

pub struct SearchPanel {
    pub(crate) field: Entity<TextField>,
    pub(crate) scopes: Vec<SharedString>,
    pub(crate) scope: usize,
    pub(crate) rows: Vec<SearchRow>,
    pub(crate) cursor: Option<usize>,
    pub(crate) glide: Glide,
    pub(crate) scroll: ScrollHandle,
    pub(crate) note: Option<SharedString>,
    _field_events: Subscription,
}

impl EventEmitter<SearchPanelEvent> for SearchPanel {}

impl SearchPanel {
    pub fn new(
        placeholder: impl Into<SharedString>,
        scopes: impl IntoIterator<Item = SharedString>,
        cx: &mut Context<Self>,
    ) -> Self {
        let placeholder = placeholder.into();
        let field = cx.new(|cx| {
            TextField::new(cx)
                .with_placeholder(placeholder.clone())
                .with_label(placeholder)
        });
        let events = cx.subscribe(
            &field,
            |this: &mut Self, _, e: &TextFieldEvent, cx| match e {
                TextFieldEvent::Changed => cx.emit(SearchPanelEvent::Query),
                TextFieldEvent::Submit => this.choose(cx),
                TextFieldEvent::Cancel => cx.emit(SearchPanelEvent::Dismissed),
            },
        );
        SearchPanel {
            field,
            scopes: scopes.into_iter().collect(),
            scope: 0,
            rows: Vec::new(),
            cursor: None,
            glide: Glide::default(),
            scroll: ScrollHandle::new(),
            note: None,
            _field_events: events,
        }
    }

    pub fn query(&self, cx: &App) -> String {
        self.field.read(cx).text().trim().to_string()
    }

    pub fn field(&self) -> &Entity<TextField> {
        &self.field
    }

    pub fn focus(&self, window: &mut Window, cx: &mut App) {
        let field = self.field.clone();
        field.update(cx, |f, cx| f.focus(window, cx));
    }

    pub fn scope(&self) -> usize {
        self.scope
    }

    pub fn set_scope(&mut self, scope: usize, cx: &mut Context<Self>) {
        if scope < self.scopes.len() && scope != self.scope {
            self.scope = scope;
            cx.emit(SearchPanelEvent::Scope(scope));
            cx.notify();
        }
    }

    pub fn cycle_scope(&mut self, forward: bool, cx: &mut Context<Self>) {
        let n = self.scopes.len();
        if n > 1 {
            let next = if forward {
                (self.scope + 1) % n
            } else {
                (self.scope + n - 1) % n
            };
            self.set_scope(next, cx);
        }
    }

    pub fn set_rows(
        &mut self,
        rows: Vec<SearchRow>,
        note: Option<SharedString>,
        cx: &mut Context<Self>,
    ) {
        self.set_rows_keep(rows, note, None, cx);
    }

    pub fn set_rows_keep(
        &mut self,
        rows: Vec<SearchRow>,
        note: Option<SharedString>,
        keep: Option<usize>,
        cx: &mut Context<Self>,
    ) {
        self.rows = rows;
        self.note = note;
        match keep.filter(|at| *at < self.rows.len()) {
            Some(at) => {
                if self.cursor != Some(at) {
                    self.cursor = Some(at);
                    self.scroll.scroll_to_item(at);
                }
            }
            None => {
                self.cursor = (!self.rows.is_empty()).then_some(0);
                self.glide = Glide::default();
                self.scroll.scroll_to_item(0);
                cx.emit(SearchPanelEvent::Highlight(self.cursor));
            }
        }
        cx.notify();
    }

    pub fn selected(&self) -> Option<usize> {
        self.cursor
    }

    pub fn select(&mut self, at: usize, cx: &mut Context<Self>) {
        if at < self.rows.len() && Some(at) != self.cursor {
            self.cursor = Some(at);
            self.scroll.scroll_to_item(at);
            cx.emit(SearchPanelEvent::Highlight(self.cursor));
            cx.notify();
        }
    }

    pub fn select_next(&mut self, cx: &mut Context<Self>) {
        let at = self
            .cursor
            .map_or(0, |at| (at + 1).min(self.rows.len().saturating_sub(1)));
        self.select(at, cx);
    }

    pub fn select_prev(&mut self, cx: &mut Context<Self>) {
        let at = self.cursor.map_or(0, |at| at.saturating_sub(1));
        self.select(at, cx);
    }

    pub fn choose(&mut self, cx: &mut Context<Self>) {
        if let Some(at) = self.cursor {
            cx.emit(SearchPanelEvent::Chosen(at));
        }
    }

    pub fn dismiss(&mut self, cx: &mut Context<Self>) {
        cx.emit(SearchPanelEvent::Dismissed);
    }
}
