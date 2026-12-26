use gpui::{
    App, AppContext, Context, Entity, EventEmitter, KeyBinding, Rgba, ScrollHandle, SharedString,
    Subscription, Window, actions,
};

use crate::selection::Glide;
use crate::text_field::{TextField, TextFieldEvent};
use crate::theme::space;

pub const KEY_CONTEXT: &str = "UiKitFilterList";
pub const WIDTH: f32 = 380.0;
pub const LIST_MAX_HEIGHT: f32 = 360.0;
pub const PANEL_PAD: f32 = 6.0;
pub const ROW_HEIGHT: f32 = space::CONTROL_HEIGHT;
pub const DETAIL_ROW_HEIGHT: f32 = 44.0;

actions!(ui_kit_filter_list, [SelectNext, SelectPrev, ToggleSelected]);

pub fn bind_keys(cx: &mut App) {
    cx.bind_keys([
        KeyBinding::new("down", SelectNext, Some(KEY_CONTEXT)),
        KeyBinding::new("up", SelectPrev, Some(KEY_CONTEXT)),
        KeyBinding::new("shift-enter", ToggleSelected, Some(KEY_CONTEXT)),
    ]);
}

#[derive(Clone, Debug, Default)]
pub struct FilterItem {
    pub(crate) label: SharedString,
    pub(crate) detail: Option<SharedString>,
    pub(crate) trailing: Option<SharedString>,
    pub(crate) color: Option<Rgba>,
    pub(crate) disabled: bool,
    pub(crate) faded: bool,
    pub(crate) glyph: Option<char>,
    pub(crate) checked: bool,
    search: Option<String>,
}

impl FilterItem {
    pub fn new(label: impl Into<SharedString>) -> Self {
        FilterItem {
            label: label.into(),
            ..FilterItem::default()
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

    pub fn color(mut self, color: Rgba) -> Self {
        self.color = Some(color);
        self
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    pub fn faded(mut self, faded: bool) -> Self {
        self.faded = faded;
        self
    }

    pub fn glyph(mut self, glyph: char) -> Self {
        self.glyph = Some(glyph);
        self
    }

    pub fn checked(mut self, checked: bool) -> Self {
        self.checked = checked;
        self
    }

    pub fn search(mut self, text: impl Into<String>) -> Self {
        self.search = Some(text.into());
        self
    }

    fn key(&self) -> &str {
        self.search.as_deref().unwrap_or(&self.label)
    }

    fn matches(&self, query: &str) -> bool {
        query.is_empty() || self.key().to_lowercase().contains(query)
    }
}

#[derive(Clone, Debug)]
pub struct FooterAction {
    pub(crate) glyph: char,
    pub(crate) label: SharedString,
    pub(crate) end: bool,
    pub(crate) enabled: bool,
}

impl FooterAction {
    pub fn new(glyph: char, label: impl Into<SharedString>) -> Self {
        FooterAction {
            glyph,
            label: label.into(),
            end: false,
            enabled: true,
        }
    }

    pub fn at_end(mut self) -> Self {
        self.end = true;
        self
    }

    pub fn enabled(mut self, enabled: bool) -> Self {
        self.enabled = enabled;
        self
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FilterListEvent {
    Chosen(usize),
    Action(usize),
    Dismissed,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct FilterListToggled(pub usize);

pub struct FilterList {
    pub(crate) toggles: bool,
    pub(crate) field: Entity<TextField>,
    pub(crate) items: Vec<FilterItem>,
    pub(crate) shown: Vec<usize>,
    pub(crate) cursor: Option<usize>,
    pub(crate) glide: Glide,
    pub(crate) scroll: ScrollHandle,
    pub(crate) empty: SharedString,
    pub(crate) footer: Vec<FooterAction>,
    pub(crate) width: f32,
    _field_events: Subscription,
}

impl EventEmitter<FilterListEvent> for FilterList {}
impl EventEmitter<FilterListToggled> for FilterList {}

impl FilterList {
    pub fn new(placeholder: impl Into<SharedString>, cx: &mut Context<Self>) -> Self {
        let placeholder = placeholder.into();
        let field = cx.new(|cx| {
            TextField::new(cx)
                .with_placeholder(placeholder.clone())
                .with_label(placeholder)
        });
        let events = cx.subscribe(
            &field,
            |this: &mut Self, _, e: &TextFieldEvent, cx| match e {
                TextFieldEvent::Changed => this.refilter(cx),
                TextFieldEvent::Submit => this.choose(cx),
                TextFieldEvent::Cancel => cx.emit(FilterListEvent::Dismissed),
            },
        );
        FilterList {
            toggles: false,
            field,
            items: Vec::new(),
            shown: Vec::new(),
            cursor: None,
            glide: Glide::default(),
            scroll: ScrollHandle::new(),
            empty: "No matches.".into(),
            footer: Vec::new(),
            width: WIDTH,
            _field_events: events,
        }
    }

    pub fn with_width(mut self, width: f32) -> Self {
        self.width = width;
        self
    }

    pub fn with_toggles(mut self) -> Self {
        self.toggles = true;
        self
    }

    pub fn with_empty(mut self, message: impl Into<SharedString>) -> Self {
        self.empty = message.into();
        self
    }

    pub fn with_footer(mut self, actions: Vec<FooterAction>) -> Self {
        self.footer = actions;
        self
    }

    pub fn with_items(mut self, items: Vec<FilterItem>, cx: &App) -> Self {
        self.items = items;
        self.apply_filter(cx);
        self
    }

    pub fn set_items(&mut self, items: Vec<FilterItem>, cx: &mut Context<Self>) {
        let kept = self.selected_key();
        self.items = items;
        self.apply_filter_keeping(kept, cx);
        if let Some(at) = self.cursor {
            self.scroll.scroll_to_item(at);
        }
        cx.notify();
    }

    pub fn field(&self) -> &Entity<TextField> {
        &self.field
    }

    pub fn focus(&self, window: &mut Window, cx: &mut App) {
        let field = self.field.clone();
        field.update(cx, |f, cx| f.focus(window, cx));
    }

    pub fn shown(&self) -> &[usize] {
        &self.shown
    }

    pub fn selected(&self) -> Option<usize> {
        self.cursor.map(|at| self.shown[at])
    }

    pub fn select_next(&mut self, cx: &mut Context<Self>) {
        self.step(1, cx);
    }

    pub fn select_prev(&mut self, cx: &mut Context<Self>) {
        self.step(-1, cx);
    }

    pub fn select_first(&mut self, cx: &mut Context<Self>) {
        self.move_to(self.enabled_from(0, 1), cx);
    }

    pub fn select_last(&mut self, cx: &mut Context<Self>) {
        let last = self.shown.len().checked_sub(1);
        self.move_to(last.and_then(|at| self.enabled_from(at, -1)), cx);
    }

    pub fn choose(&mut self, cx: &mut Context<Self>) {
        if let Some(index) = self.selected() {
            cx.emit(FilterListEvent::Chosen(index));
        }
    }

    pub(crate) fn choose_at(&mut self, at: usize, cx: &mut Context<Self>) {
        if self.enabled(at) {
            self.move_to(Some(at), cx);
            self.choose(cx);
        }
    }

    pub(crate) fn clicked(&mut self, at: usize, extends: bool, cx: &mut Context<Self>) {
        if !(self.toggles && extends) {
            self.choose_at(at, cx);
        } else if self.enabled(at) {
            self.move_to(Some(at), cx);
            self.toggle(cx);
        }
    }

    pub(crate) fn toggle(&mut self, cx: &mut Context<Self>) {
        if let Some(at) = self.cursor.filter(|at| self.enabled(*at)) {
            cx.emit(FilterListToggled(self.shown[at]));
        }
    }

    fn enabled(&self, at: usize) -> bool {
        self.shown.get(at).is_some_and(|&i| !self.items[i].disabled)
    }

    fn enabled_from(&self, start: usize, dir: isize) -> Option<usize> {
        let mut at = start as isize;
        while at >= 0 && (at as usize) < self.shown.len() {
            if self.enabled(at as usize) {
                return Some(at as usize);
            }
            at += dir;
        }
        None
    }

    fn step(&mut self, dir: isize, cx: &mut Context<Self>) {
        let next = match self.cursor {
            None if dir > 0 => self.enabled_from(0, 1),
            None => self
                .shown
                .len()
                .checked_sub(1)
                .and_then(|at| self.enabled_from(at, -1)),
            Some(at) => {
                let from = at as isize + dir;
                (from >= 0)
                    .then(|| self.enabled_from(from as usize, dir))
                    .flatten()
                    .or(Some(at))
            }
        };
        self.move_to(next, cx);
    }

    fn move_to(&mut self, at: Option<usize>, cx: &mut Context<Self>) {
        if at.is_some() && at != self.cursor {
            self.cursor = at;
            if let Some(at) = at {
                self.scroll.scroll_to_item(at);
            }
            cx.notify();
        }
    }

    fn selected_key(&self) -> Option<String> {
        self.selected().map(|i| self.items[i].key().to_string())
    }

    fn apply_filter(&mut self, cx: &App) {
        let kept = self.selected_key();
        self.apply_filter_keeping(kept, cx);
    }

    fn apply_filter_keeping(&mut self, kept: Option<String>, cx: &App) {
        let query = self.field.read(cx).text().trim().to_lowercase();
        self.shown = (0..self.items.len())
            .filter(|&i| self.items[i].matches(&query))
            .collect();
        self.cursor = kept
            .and_then(|k| self.shown.iter().position(|&i| self.items[i].key() == k))
            .filter(|&at| self.enabled(at))
            .or_else(|| self.enabled_from(0, 1));
        self.glide = Glide::default();
    }

    fn refilter(&mut self, cx: &mut Context<Self>) {
        self.apply_filter(cx);
        if let Some(at) = self.cursor {
            self.scroll.scroll_to_item(at);
        }
        cx.notify();
    }
}
