use std::collections::HashMap;
use std::ops::Range;
use std::rc::{Rc, Weak};

use gpui::{
    AnyWindowHandle, App, Bounds, Context, EventEmitter, FocusHandle, Global, KeyBinding, Pixels,
    Point, ScrollHandle, SharedString, Subscription, WeakEntity, Window, WindowId, actions,
};

use crate::markdown::Block;
use crate::markdown_code::CodeColors;
use crate::markdown_copy::Copied;
use crate::markdown_select_flat::Flat;
use crate::markdown_select_frame::Frame;
use crate::markdown_select_mouse::Press;

actions!(
    ui_kit_markdown_text,
    [CopyMarkdownText, SelectAllMarkdownText, ClearMarkdownText]
);

pub const MARKDOWN_TEXT_CONTEXT: &str = "KitMarkdownText";

// BUG: `secondary-` panics in `KeyBinding::new` at the pinned gpui rev, so the modifier is chosen explicitly.
pub fn bind_keys(cx: &mut App) {
    let (copy, all) = if cfg!(target_os = "macos") {
        ("cmd-c", "cmd-a")
    } else {
        ("ctrl-c", "ctrl-a")
    };
    cx.bind_keys([
        KeyBinding::new(copy, CopyMarkdownText, Some(MARKDOWN_TEXT_CONTEXT)),
        KeyBinding::new(all, SelectAllMarkdownText, Some(MARKDOWN_TEXT_CONTEXT)),
        KeyBinding::new("escape", ClearMarkdownText, Some(MARKDOWN_TEXT_CONTEXT)),
    ]);
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MarkdownTextEvent {
    Selected,
    Cleared,
}

#[derive(Default)]
struct Owners(HashMap<WindowId, WeakEntity<MarkdownText>>);

impl Global for Owners {}

#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) struct Selection {
    pub(crate) anchor: usize,
    pub(crate) head: usize,
}

pub(crate) enum Body {
    Blocks(Vec<Block>),
    Plain,
}

pub struct MarkdownText {
    pub(crate) body: Body,
    pub(crate) flat: Flat,
    pub(crate) colors: CodeColors,
    pub(crate) label: SharedString,
    pub(crate) scroll: Option<ScrollHandle>,
    pub(crate) inherits_text: bool,
    pub(crate) dimmed: Range<usize>,
    pub(crate) copied: Option<Copied>,
    pub(crate) selection: Option<Selection>,
    pub(crate) press: Option<Press>,
    pub(crate) released: Option<Point<Pixels>>,
    pub(crate) shown: Weak<Frame>,
    pub(crate) focus: FocusHandle,
    pub(crate) before: Option<FocusHandle>,
    window: Option<AnyWindowHandle>,
    _focus_lost: Option<Subscription>,
}

impl EventEmitter<MarkdownTextEvent> for MarkdownText {}

impl MarkdownText {
    pub fn new(cx: &mut Context<Self>) -> Self {
        Self {
            body: Body::Blocks(Vec::new()),
            flat: Flat::of_blocks(&[]),
            colors: CodeColors::default(),
            label: "Text".into(),
            scroll: None,
            inherits_text: false,
            dimmed: 0..0,
            copied: None,
            selection: None,
            press: None,
            released: None,
            shown: Weak::new(),
            focus: cx.focus_handle(),
            before: None,
            window: None,
            _focus_lost: None,
        }
    }

    pub fn scrollable(mut self) -> Self {
        self.scroll = Some(ScrollHandle::new());
        self
    }

    pub fn with_inherited_text(mut self) -> Self {
        self.inherits_text = true;
        self
    }

    pub fn with_label(mut self, label: impl Into<SharedString>) -> Self {
        self.label = label.into();
        self
    }

    pub fn set_blocks(&mut self, blocks: Vec<Block>, cx: &mut Context<Self>) {
        let flat = Flat::of_blocks(&blocks);
        self.replace(Body::Blocks(blocks), flat, cx);
    }

    pub fn set_plain(&mut self, text: impl Into<SharedString>, cx: &mut Context<Self>) {
        self.replace(Body::Plain, Flat::plain(text.into(), None), cx);
    }

    pub fn dim(&mut self, range: Range<usize>, cx: &mut Context<Self>) {
        self.dimmed = range;
        cx.notify();
    }

    pub(crate) fn replace(&mut self, body: Body, flat: Flat, cx: &mut Context<Self>) {
        let selected = self.selection.map_or(0, |s| s.anchor.max(s.head));
        let used = self.press.as_ref().map_or(0, |p| p.at).max(selected);
        let same = flat.text.get(..used) == self.flat.text.get(..used);
        if !same {
            self.clear_selection(cx);
        }
        self.body = body;
        self.flat = flat;
        self.colors.text_changed();
        self.shown = Weak::new();
        cx.notify();
    }

    pub(crate) fn selected(&self) -> Option<Range<usize>> {
        self.selection
            .map(|s| s.anchor.min(s.head)..s.anchor.max(s.head))
            .filter(|range| !range.is_empty())
    }

    pub fn text(&self) -> &SharedString {
        &self.flat.text
    }

    pub fn selected_text(&self) -> Option<String> {
        self.flat.text.get(self.selected()?).map(str::to_owned)
    }

    pub fn selection_bounds(&self) -> Option<Bounds<Pixels>> {
        self.shown.upgrade()?.bounds_of(&self.selected()?)
    }

    pub fn selection_released_at(&self) -> Option<Point<Pixels>> {
        self.released
            .filter(|_| self.press.is_none() && self.selected().is_some())
    }

    pub fn selection_contains(&self, position: Point<Pixels>) -> bool {
        match (self.shown.upgrade(), self.selected()) {
            (Some(shown), Some(range)) => shown.covers(&range, position),
            _ => false,
        }
    }

    pub fn clear_selection(&mut self, cx: &mut Context<Self>) {
        self.press = None;
        self.released = None;
        if self.selection.take().is_some() {
            cx.emit(MarkdownTextEvent::Cleared);
            cx.notify();
        }
        self.give_focus_back(cx);
    }

    fn give_focus_back(&mut self, cx: &mut Context<Self>) {
        let Some(window) = self.window.take() else {
            return;
        };
        self._focus_lost = None;
        let before = self.before.take();
        let focus = self.focus.clone();
        cx.defer(move |cx| {
            window
                .update(cx, |_, window, cx| {
                    if focus.is_focused(window) {
                        match before {
                            Some(before) => window.focus(&before, cx),
                            None => window.blur(cx),
                        }
                    }
                })
                .ok();
        });
    }

    pub(crate) fn own_window(&mut self, window: &Window, cx: &mut Context<Self>) {
        let me = cx.weak_entity();
        let id = window.window_handle().window_id();
        let old = cx.default_global::<Owners>().0.insert(id, me);
        if let Some(old) = old.filter(|old| old.entity_id() != cx.entity_id()) {
            old.update(cx, |old, cx| old.clear_selection(cx)).ok();
        }
    }

    pub(crate) fn take_focus(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.selected().is_none() || self.focus.is_focused(window) {
            return;
        }
        self.before = window.focused(cx);
        self.window = Some(window.window_handle());
        window.focus(&self.focus, cx);
        self._focus_lost = Some(cx.on_focus_lost(window, |this, window, cx| {
            if this.focus.is_focused(window)
                && let Some(before) = this.before.clone()
            {
                window.focus(&before, cx);
            }
        }));
    }

    pub(crate) fn shows(&self, frame: &Rc<Frame>) -> bool {
        self.shown
            .upgrade()
            .is_some_and(|shown| Rc::ptr_eq(&shown, frame))
    }
}
