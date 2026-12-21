use std::ops::Range;
use std::rc::Rc;
use std::time::Instant;

use gpui::{
    AnyElement, App, Bounds, ClipboardItem, Context, CursorStyle, DismissEvent, Entity,
    EntityInputHandler, EventEmitter, FocusHandle, Focusable, KeyBinding, MouseButton,
    MouseDownEvent, MouseUpEvent, Pixels, Point, Role, ShapedLine, SharedString, Subscription,
    Window, actions, div, point, prelude::*, px,
};
use unicode_segmentation::UnicodeSegmentation;

use crate::focus::FocusHome;
use crate::menu::ContextMenu;
use crate::scrollbar::scrollbar;
use crate::text_field_area::{AreaElement, TextScroll};
use crate::text_field_element::TextElement;
use crate::text_field_history::{EditKind, History, Snapshot};
use crate::text_field_menu::{self, Applicable};
use crate::text_field_multiline::{MULTILINE_CONTEXT, SUBMITTING_CONTEXT};
use crate::text_field_rows::Wrapped;
use crate::text_field_word::{next_word_start, previous_word_start, word_at};
use crate::theme::{self, palette, radius, space, text};

pub const KEY_CONTEXT: &str = "UiKitTextField";
pub const LINE_HEIGHT: f32 = text::LINE_BODY;
pub const CARET_WIDTH: f32 = 1.0;
pub const MULTILINE_PAD_Y: f32 = (space::CONTROL_HEIGHT - LINE_HEIGHT) / 2.0 - 1.0;

actions!(
    ui_kit_text_field,
    [
        Backspace,
        Delete,
        Left,
        Right,
        SelectLeft,
        SelectRight,
        WordLeft,
        WordRight,
        SelectWordLeft,
        SelectWordRight,
        SelectAll,
        Home,
        End,
        SelectHome,
        SelectEnd,
        Paste,
        Cut,
        Copy,
        Undo,
        Redo,
        WordBackspace,
        WordDelete,
        Submit,
        Cancel,
        ShowMenu,
    ]
);

// BUG: `secondary-` panics in `KeyBinding::new` at the pinned gpui rev, so the modifier is chosen
// explicitly (cmd on macOS, ctrl elsewhere).
pub fn bind_keys(cx: &mut App) {
    let ctx = Some(KEY_CONTEXT);
    let mac = cfg!(target_os = "macos");
    let (all, copy, cut, paste) = if mac {
        ("cmd-a", "cmd-c", "cmd-x", "cmd-v")
    } else {
        ("ctrl-a", "ctrl-c", "ctrl-x", "ctrl-v")
    };
    let (word_left, word_right, select_word_left, select_word_right) = if mac {
        ("alt-left", "alt-right", "alt-shift-left", "alt-shift-right")
    } else {
        (
            "ctrl-left",
            "ctrl-right",
            "ctrl-shift-left",
            "ctrl-shift-right",
        )
    };
    let (undo, redo) = if mac {
        ("cmd-z", "cmd-shift-z")
    } else {
        ("ctrl-z", "ctrl-shift-z")
    };
    let (word_backspace, word_delete) = if mac {
        ("alt-backspace", "alt-delete")
    } else {
        ("ctrl-backspace", "ctrl-delete")
    };
    cx.bind_keys([
        KeyBinding::new(undo, Undo, ctx),
        KeyBinding::new(redo, Redo, ctx),
        KeyBinding::new(if mac { "cmd-y" } else { "ctrl-y" }, Redo, ctx),
        KeyBinding::new(word_backspace, WordBackspace, ctx),
        KeyBinding::new(word_delete, WordDelete, ctx),
        KeyBinding::new("backspace", Backspace, ctx),
        KeyBinding::new("delete", Delete, ctx),
        KeyBinding::new("left", Left, ctx),
        KeyBinding::new("right", Right, ctx),
        KeyBinding::new("shift-left", SelectLeft, ctx),
        KeyBinding::new("shift-right", SelectRight, ctx),
        KeyBinding::new(word_left, WordLeft, ctx),
        KeyBinding::new(word_right, WordRight, ctx),
        KeyBinding::new(select_word_left, SelectWordLeft, ctx),
        KeyBinding::new(select_word_right, SelectWordRight, ctx),
        KeyBinding::new("home", Home, ctx),
        KeyBinding::new("end", End, ctx),
        KeyBinding::new("shift-home", SelectHome, ctx),
        KeyBinding::new("shift-end", SelectEnd, ctx),
        KeyBinding::new(all, SelectAll, ctx),
        KeyBinding::new(copy, Copy, ctx),
        KeyBinding::new(cut, Cut, ctx),
        KeyBinding::new(paste, Paste, ctx),
        KeyBinding::new("enter", Submit, ctx),
        KeyBinding::new("escape", Cancel, ctx),
        KeyBinding::new("shift-f10", ShowMenu, ctx),
        KeyBinding::new("menu", ShowMenu, ctx),
    ]);
    crate::text_field_multiline::bind_keys(cx);
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TextFieldEvent {
    Changed,
    Submit,
    Cancel,
}

pub struct TextField {
    pub(crate) focus_handle: FocusHandle,
    pub(crate) content: SharedString,
    pub(crate) placeholder: SharedString,
    label: SharedString,
    pub(crate) selected_range: Range<usize>,
    pub(crate) selection_reversed: bool,
    pub(crate) marked_range: Option<Range<usize>>,
    pub(crate) last_layout: Option<ShapedLine>,
    pub(crate) last_bounds: Option<Bounds<Pixels>>,
    pub(crate) scroll: Pixels,
    pub(crate) is_selecting: bool,
    word_anchor: Option<Range<usize>>,
    pub(crate) history: History,
    menu: Option<(Entity<ContextMenu>, Subscription)>,
    pub(crate) disabled: bool,
    bare: bool,
    pub(crate) multiline: Option<(usize, usize)>,
    pub(crate) submit_on_enter: bool,
    pub(crate) wrapped: Option<Rc<Wrapped>>,
    pub(crate) scroll_y: TextScroll,
    pub(crate) caret_seen: Option<(usize, usize)>,
    pub(crate) goal_x: Option<Pixels>,
}

impl EventEmitter<TextFieldEvent> for TextField {}

impl Focusable for TextField {
    fn focus_handle(&self, _: &App) -> FocusHandle {
        self.focus_handle.clone()
    }
}

impl TextField {
    pub fn new(cx: &mut Context<Self>) -> Self {
        Self {
            focus_handle: cx.focus_handle().tab_stop(true),
            content: SharedString::default(),
            placeholder: SharedString::default(),
            label: SharedString::default(),
            selected_range: 0..0,
            selection_reversed: false,
            marked_range: None,
            last_layout: None,
            last_bounds: None,
            scroll: px(0.0),
            is_selecting: false,
            word_anchor: None,
            history: History::default(),
            menu: None,
            disabled: false,
            bare: false,
            multiline: None,
            submit_on_enter: false,
            wrapped: None,
            scroll_y: TextScroll::default(),
            caret_seen: None,
            goal_x: None,
        }
    }

    pub fn bare(mut self) -> Self {
        self.bare = true;
        self
    }

    pub fn with_text(mut self, text: impl Into<SharedString>) -> Self {
        self.content = text.into();
        self.selected_range = self.content.len()..self.content.len();
        self
    }

    pub fn with_placeholder(mut self, placeholder: impl Into<SharedString>) -> Self {
        self.placeholder = placeholder.into();
        self
    }

    pub fn with_label(mut self, label: impl Into<SharedString>) -> Self {
        self.label = label.into();
        self
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.focus_handle = self.focus_handle.clone().tab_stop(!disabled);
        self.disabled = disabled;
        self
    }

    pub fn set_disabled(&mut self, disabled: bool, cx: &mut Context<Self>) {
        if disabled != self.disabled {
            self.focus_handle = self.focus_handle.clone().tab_stop(!disabled);
            self.disabled = disabled;
            self.is_selecting = false;
            cx.notify();
        }
    }

    pub fn is_disabled(&self) -> bool {
        self.disabled
    }

    pub fn text(&self) -> &str {
        &self.content
    }

    pub fn set_text(&mut self, text: impl Into<SharedString>, cx: &mut Context<Self>) {
        self.content = text.into();
        self.selected_range = self.content.len()..self.content.len();
        self.selection_reversed = false;
        self.marked_range = None;
        self.history.clear();
        cx.notify();
    }

    pub fn set_placeholder(
        &mut self,
        placeholder: impl Into<SharedString>,
        cx: &mut Context<Self>,
    ) {
        let placeholder = placeholder.into();
        if placeholder != self.placeholder {
            self.placeholder = placeholder;
            cx.notify();
        }
    }

    pub fn select_all(&mut self, cx: &mut Context<Self>) {
        self.selected_range = 0..self.content.len();
        self.selection_reversed = false;
        cx.notify();
    }

    pub fn focus(&self, window: &mut Window, cx: &mut App) {
        if !self.disabled {
            window.focus(&self.focus_handle, cx);
        }
    }

    pub fn is_focused(&self, window: &Window) -> bool {
        self.focus_handle.is_focused(window)
    }

    fn left(&mut self, _: &Left, window: &mut Window, cx: &mut Context<Self>) {
        if self.selected_range.is_empty() {
            self.move_to(self.previous_boundary(self.cursor_offset()), window, cx);
        } else {
            self.move_to(self.selected_range.start, window, cx)
        }
    }

    fn right(&mut self, _: &Right, window: &mut Window, cx: &mut Context<Self>) {
        if self.selected_range.is_empty() {
            self.move_to(self.next_boundary(self.selected_range.end), window, cx);
        } else {
            self.move_to(self.selected_range.end, window, cx)
        }
    }

    fn select_left(&mut self, _: &SelectLeft, window: &mut Window, cx: &mut Context<Self>) {
        self.select_to(self.previous_boundary(self.cursor_offset()), window, cx);
    }

    fn select_right(&mut self, _: &SelectRight, window: &mut Window, cx: &mut Context<Self>) {
        self.select_to(self.next_boundary(self.cursor_offset()), window, cx);
    }

    fn word_left(&mut self, _: &WordLeft, window: &mut Window, cx: &mut Context<Self>) {
        self.move_to(
            previous_word_start(&self.content, self.cursor_offset()),
            window,
            cx,
        );
    }

    fn word_right(&mut self, _: &WordRight, window: &mut Window, cx: &mut Context<Self>) {
        self.move_to(
            next_word_start(&self.content, self.cursor_offset()),
            window,
            cx,
        );
    }

    fn select_word_left(
        &mut self,
        _: &SelectWordLeft,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.select_to(
            previous_word_start(&self.content, self.cursor_offset()),
            window,
            cx,
        );
    }

    fn select_word_right(
        &mut self,
        _: &SelectWordRight,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.select_to(
            next_word_start(&self.content, self.cursor_offset()),
            window,
            cx,
        );
    }

    fn on_select_all(&mut self, _: &SelectAll, window: &mut Window, cx: &mut Context<Self>) {
        self.move_to(0, window, cx);
        self.select_to(self.content.len(), window, cx)
    }

    fn home(&mut self, _: &Home, window: &mut Window, cx: &mut Context<Self>) {
        self.move_to(self.home_of(self.cursor_offset()), window, cx);
    }

    fn end(&mut self, _: &End, window: &mut Window, cx: &mut Context<Self>) {
        self.move_to(self.end_of(self.cursor_offset()), window, cx);
    }

    fn select_home(&mut self, _: &SelectHome, window: &mut Window, cx: &mut Context<Self>) {
        self.select_to(self.home_of(self.cursor_offset()), window, cx);
    }

    fn select_end(&mut self, _: &SelectEnd, window: &mut Window, cx: &mut Context<Self>) {
        self.select_to(self.end_of(self.cursor_offset()), window, cx);
    }

    fn backspace(&mut self, _: &Backspace, window: &mut Window, cx: &mut Context<Self>) {
        if !self.selected_range.is_empty() || self.marked_range.is_some() {
            self.replace_text_in_range(None, "", window, cx);
            return;
        }
        let cursor = self.cursor_offset();
        let prev = self.previous_boundary(cursor);
        if cursor != prev {
            self.edit_range(prev..cursor, "", EditKind::DeleteBack, window, cx);
        }
    }

    fn delete(&mut self, _: &Delete, window: &mut Window, cx: &mut Context<Self>) {
        if !self.selected_range.is_empty() || self.marked_range.is_some() {
            self.replace_text_in_range(None, "", window, cx);
            return;
        }
        let cursor = self.cursor_offset();
        let next = self.next_boundary(cursor);
        if cursor != next {
            self.edit_range(cursor..next, "", EditKind::DeleteForward, window, cx);
        }
    }

    fn word_backspace(&mut self, _: &WordBackspace, window: &mut Window, cx: &mut Context<Self>) {
        if self.selected_range.is_empty() {
            let prev = previous_word_start(&self.content, self.cursor_offset());
            if self.cursor_offset() == prev {
                return;
            }
            self.select_to(prev, window, cx)
        }
        self.replace_text_in_range(None, "", window, cx)
    }

    fn word_delete(&mut self, _: &WordDelete, window: &mut Window, cx: &mut Context<Self>) {
        if self.selected_range.is_empty() {
            let next = next_word_start(&self.content, self.cursor_offset());
            if self.cursor_offset() == next {
                return;
            }
            self.select_to(next, window, cx)
        }
        self.replace_text_in_range(None, "", window, cx)
    }

    fn paste(&mut self, _: &Paste, window: &mut Window, cx: &mut Context<Self>) {
        if self.marked_range.is_some() {
            return;
        }
        if let Some(text) = cx.read_from_clipboard().and_then(|item| item.text()) {
            let text = if self.multiline.is_some() {
                text.replace("\r\n", "\n").replace('\r', "\n")
            } else {
                text.replace(['\r', '\n'], " ")
            };
            self.edit(None, &text, EditKind::Other, window, cx);
        }
    }

    pub(crate) fn snapshot(&self) -> Snapshot {
        Snapshot {
            text: self.content.to_string(),
            selection: self.selected_range.clone(),
            reversed: self.selection_reversed,
        }
    }

    fn restore(&mut self, snapshot: Snapshot, window: &Window, cx: &mut Context<Self>) {
        self.content = snapshot.text.into();
        self.selected_range = snapshot.selection;
        self.selection_reversed = snapshot.reversed;
        self.marked_range = None;
        window.notify_text_input_changed(&self.focus_handle);
        window.notify_text_selection_changed(&self.focus_handle);
        cx.emit(TextFieldEvent::Changed);
        cx.notify();
    }

    fn undo(&mut self, _: &Undo, window: &mut Window, cx: &mut Context<Self>) {
        if self.marked_range.is_some() {
            return;
        }
        if let Some(step) = self.history.undo(self.snapshot()) {
            self.restore(step, window, cx);
        }
    }

    fn redo(&mut self, _: &Redo, window: &mut Window, cx: &mut Context<Self>) {
        if self.marked_range.is_some() {
            return;
        }
        if let Some(step) = self.history.redo(self.snapshot()) {
            self.restore(step, window, cx);
        }
    }

    pub(crate) fn edit(
        &mut self,
        range_utf16: Option<Range<usize>>,
        new_text: &str,
        kind: EditKind,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let range = range_utf16
            .as_ref()
            .map(|range_utf16| self.range_from_utf16(range_utf16))
            .or(self.marked_range.clone())
            .unwrap_or(self.selected_range.clone());
        self.edit_range(range, new_text, kind, window, cx);
    }

    fn edit_range(
        &mut self,
        range: Range<usize>,
        new_text: &str,
        kind: EditKind,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let composing = self.marked_range.is_some();
        let caret_after = match kind {
            EditKind::DeleteForward => range.start,
            _ => range.start + new_text.len(),
        };
        if !composing {
            self.history
                .record(self.snapshot(), kind, new_text, caret_after, Instant::now());
        }
        self.splice(&range, new_text);
        self.selected_range = range.start + new_text.len()..range.start + new_text.len();
        self.selection_reversed = false;
        self.marked_range.take();
        window.notify_text_input_changed(&self.focus_handle);
        cx.emit(TextFieldEvent::Changed);
        cx.notify();
    }

    fn copy(&mut self, _: &Copy, _: &mut Window, cx: &mut Context<Self>) {
        if self.selected_range.is_empty() {
            cx.propagate();
        } else {
            cx.write_to_clipboard(ClipboardItem::new_string(
                self.content[self.selected_range.clone()].to_string(),
            ));
        }
    }

    fn cut(&mut self, _: &Cut, window: &mut Window, cx: &mut Context<Self>) {
        if !self.selected_range.is_empty() {
            cx.write_to_clipboard(ClipboardItem::new_string(
                self.content[self.selected_range.clone()].to_string(),
            ));
            self.replace_text_in_range(None, "", window, cx)
        }
    }

    fn submit(&mut self, _: &Submit, window: &mut Window, cx: &mut Context<Self>) {
        if self.multiline.is_some() && !self.submit_on_enter {
            self.replace_text_in_range(None, "\n", window, cx);
        } else {
            cx.emit(TextFieldEvent::Submit);
        }
    }

    fn cancel(&mut self, _: &Cancel, _: &mut Window, cx: &mut Context<Self>) {
        cx.emit(TextFieldEvent::Cancel);
    }

    fn on_mouse_down(
        &mut self,
        event: &MouseDownEvent,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.word_anchor = None;
        let at = self.index_for_mouse_position(event.position);
        match event.click_count {
            0 | 1 => {
                self.is_selecting = true;
                if event.modifiers.shift {
                    self.select_to(at, window, cx);
                } else {
                    self.move_to(at, window, cx)
                }
            }
            2 => {
                self.is_selecting = true;
                let word = word_at(&self.content, self.index_for_hit(event.position));
                self.set_selection(word.clone(), false, window, cx);
                self.word_anchor = Some(word);
            }
            _ => {
                self.is_selecting = false;
                self.set_selection(0..self.content.len(), false, window, cx);
            }
        }
    }

    fn on_right_mouse_down(
        &mut self,
        event: &MouseDownEvent,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        cx.stop_propagation();
        self.open_menu(event.position, window, cx);
    }

    fn show_menu(&mut self, _: &ShowMenu, window: &mut Window, cx: &mut Context<Self>) {
        if self.multiline.is_some() {
            if let Some(at) = self.area_caret_bottom() {
                self.open_menu(at, window, cx);
            }
            return;
        }
        let (Some(bounds), Some(line)) = (self.last_bounds.as_ref(), self.last_layout.as_ref())
        else {
            return;
        };
        let at = point(
            bounds.left() - self.scroll + line.x_for_index(self.cursor_offset()),
            bounds.bottom(),
        );
        self.open_menu(at, window, cx);
    }

    fn open_menu(&mut self, position: Point<Pixels>, window: &mut Window, cx: &mut Context<Self>) {
        window.focus(&self.focus_handle, cx);
        let can = Applicable {
            undo: self.marked_range.is_none() && self.history.can_undo(&self.content),
            redo: self.marked_range.is_none() && self.history.can_redo(&self.content),
            selection: !self.selected_range.is_empty(),
            paste: self.marked_range.is_none()
                && cx
                    .read_from_clipboard()
                    .and_then(|item| item.text())
                    .is_some_and(|t| !t.is_empty()),
            select_all: self.selected_range.len() < self.content.len(),
        };
        let menu = cx.new(|cx| ContextMenu::new(position, text_field_menu::items(can), window, cx));
        let dismissed = cx.subscribe(&menu, |this, _, _: &DismissEvent, cx| {
            this.menu = None;
            cx.notify();
        });
        self.menu = Some((menu, dismissed));
        cx.notify();
    }

    fn on_mouse_up(&mut self, _: &MouseUpEvent, _: &mut Window, _: &mut Context<Self>) {
        self.is_selecting = false;
        self.word_anchor = None;
    }

    pub(crate) fn drag_to(
        &mut self,
        position: Point<Pixels>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if !self.is_selecting {
            return;
        }
        let Some(anchor) = self.word_anchor.clone() else {
            self.select_to(self.index_for_mouse_position(position), window, cx);
            return;
        };
        let word = word_at(&self.content, self.index_for_hit(position));
        let reversed = word.start < anchor.start;
        let range = word.start.min(anchor.start)..word.end.max(anchor.end);
        self.set_selection(range, reversed, window, cx);
    }

    fn set_selection(
        &mut self,
        range: Range<usize>,
        reversed: bool,
        window: &Window,
        cx: &mut Context<Self>,
    ) {
        self.history.break_run();
        self.selected_range = range;
        self.selection_reversed = reversed;
        window.notify_text_selection_changed(&self.focus_handle);
        cx.notify()
    }

    fn index_for_hit(&self, position: Point<Pixels>) -> usize {
        if self.multiline.is_some() {
            return self.area_index(position);
        }
        let (Some(bounds), Some(line)) = (self.last_bounds.as_ref(), self.last_layout.as_ref())
        else {
            return 0;
        };
        if self.content.is_empty() {
            return 0;
        }
        let x = position.x - bounds.left() + self.scroll;
        line.index_for_x(x)
            .unwrap_or_else(|| line.closest_index_for_x(x))
            .min(self.content.len())
    }

    pub(crate) fn move_to(&mut self, offset: usize, window: &Window, cx: &mut Context<Self>) {
        self.history.break_run();
        self.goal_x = None;
        self.selected_range = offset..offset;
        self.selection_reversed = false;
        window.notify_text_selection_changed(&self.focus_handle);
        cx.notify()
    }

    pub(crate) fn cursor_offset(&self) -> usize {
        if self.selection_reversed {
            self.selected_range.start
        } else {
            self.selected_range.end
        }
    }

    fn index_for_mouse_position(&self, position: Point<Pixels>) -> usize {
        if self.content.is_empty() {
            return 0;
        }
        if self.multiline.is_some() {
            return self.area_index(position);
        }
        let (Some(bounds), Some(line)) = (self.last_bounds.as_ref(), self.last_layout.as_ref())
        else {
            return 0;
        };
        line.closest_index_for_x(position.x - bounds.left() + self.scroll)
    }

    pub(crate) fn select_to(&mut self, offset: usize, window: &Window, cx: &mut Context<Self>) {
        self.history.break_run();
        self.goal_x = None;
        if self.selection_reversed {
            self.selected_range.start = offset
        } else {
            self.selected_range.end = offset
        };
        if self.selected_range.end < self.selected_range.start {
            self.selection_reversed = !self.selection_reversed;
            self.selected_range = self.selected_range.end..self.selected_range.start;
        }
        window.notify_text_selection_changed(&self.focus_handle);
        cx.notify()
    }

    fn offset_from_utf16(&self, offset: usize) -> usize {
        let mut utf8_offset = 0;
        let mut utf16_count = 0;
        for ch in self.content.chars() {
            if utf16_count >= offset {
                break;
            }
            utf16_count += ch.len_utf16();
            utf8_offset += ch.len_utf8();
        }
        utf8_offset
    }

    pub(crate) fn offset_to_utf16(&self, offset: usize) -> usize {
        let mut utf16_offset = 0;
        let mut utf8_count = 0;
        for ch in self.content.chars() {
            if utf8_count >= offset {
                break;
            }
            utf8_count += ch.len_utf8();
            utf16_offset += ch.len_utf16();
        }
        utf16_offset
    }

    pub(crate) fn range_to_utf16(&self, range: &Range<usize>) -> Range<usize> {
        self.offset_to_utf16(range.start)..self.offset_to_utf16(range.end)
    }

    pub(crate) fn range_from_utf16(&self, range_utf16: &Range<usize>) -> Range<usize> {
        self.offset_from_utf16(range_utf16.start)..self.offset_from_utf16(range_utf16.end)
    }

    fn previous_boundary(&self, offset: usize) -> usize {
        self.content
            .grapheme_indices(true)
            .rev()
            .find_map(|(idx, _)| (idx < offset).then_some(idx))
            .unwrap_or(0)
    }

    fn next_boundary(&self, offset: usize) -> usize {
        self.content
            .grapheme_indices(true)
            .find_map(|(idx, _)| (idx > offset).then_some(idx))
            .unwrap_or(self.content.len())
    }

    pub(crate) fn splice(&mut self, range: &Range<usize>, new_text: &str) {
        self.content =
            (self.content[0..range.start].to_owned() + new_text + &self.content[range.end..])
                .into();
    }
}

impl Render for TextField {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let p = palette();
        let focused = self.focus_handle.is_focused(window);
        let enabled = !self.disabled;
        let multiline = self.multiline.is_some();
        let text: AnyElement = if multiline {
            AreaElement { field: cx.entity() }.into_any_element()
        } else {
            TextElement { field: cx.entity() }.into_any_element()
        };
        if focused && !enabled {
            let handle = self.focus_handle.clone();
            window.defer(cx, move |window, cx| {
                if handle.is_focused(window) {
                    handle.dispatch_action(&FocusHome, window, cx);
                }
                if handle.is_focused(window) {
                    window.blur(cx);
                }
            });
        }
        let field = div()
            .id(("text-field", cx.entity_id()))
            .children(crate::snapshot::tag(format!(
                "text field \"{}\" = \"{}\"",
                self.label,
                self.text()
            )))
            .role(Role::TextInput)
            .aria_label(self.label.clone())
            .aria_value(self.content.clone())
            .aria_placeholder(self.placeholder.clone())
            .key_context(if multiline && self.submit_on_enter {
                SUBMITTING_CONTEXT
            } else if multiline {
                MULTILINE_CONTEXT
            } else {
                KEY_CONTEXT
            })
            .track_focus(&self.focus_handle)
            .when(enabled, |f| {
                f.on_action(cx.listener(Self::backspace))
                    .on_action(cx.listener(Self::delete))
                    .on_action(cx.listener(Self::word_backspace))
                    .on_action(cx.listener(Self::word_delete))
                    .on_action(cx.listener(Self::undo))
                    .on_action(cx.listener(Self::redo))
                    .on_action(cx.listener(Self::left))
                    .on_action(cx.listener(Self::right))
                    .on_action(cx.listener(Self::select_left))
                    .on_action(cx.listener(Self::select_right))
                    .on_action(cx.listener(Self::word_left))
                    .on_action(cx.listener(Self::word_right))
                    .on_action(cx.listener(Self::select_word_left))
                    .on_action(cx.listener(Self::select_word_right))
                    .on_action(cx.listener(Self::on_select_all))
                    .on_action(cx.listener(Self::home))
                    .on_action(cx.listener(Self::end))
                    .on_action(cx.listener(Self::select_home))
                    .on_action(cx.listener(Self::select_end))
                    .on_action(cx.listener(Self::paste))
                    .on_action(cx.listener(Self::cut))
                    .on_action(cx.listener(Self::copy))
                    .on_action(cx.listener(Self::submit))
                    .on_action(cx.listener(Self::cancel))
                    .on_action(cx.listener(Self::show_menu))
            })
            .when(enabled && multiline, |f| {
                f.on_action(cx.listener(Self::line_up))
                    .on_action(cx.listener(Self::line_down))
                    .on_action(cx.listener(Self::select_line_up))
                    .on_action(cx.listener(Self::select_line_down))
                    .on_action(cx.listener(Self::insert_line))
                    .on_scroll(cx.listener(Self::on_wheel))
            })
            .flex()
            .w_full()
            .map(|f| {
                if !multiline {
                    f.items_center().h(px(space::CONTROL_HEIGHT))
                } else if self.bare {
                    f.relative()
                } else {
                    f.relative().py(px(MULTILINE_PAD_Y))
                }
            })
            .when(!self.bare, |f| {
                f.px(px(space::ITEM_X))
                    .rounded(px(radius::FIELD))
                    .border_1()
                    .border_color(if focused { p.primary } else { p.control_line })
                    .bg(p.control)
            })
            .text_size(px(text::BODY))
            .line_height(px(LINE_HEIGHT))
            .text_color(p.text)
            .overflow_hidden()
            .child(text)
            .when(multiline, |f| {
                f.child(scrollbar(
                    ("text-field-bar", cx.entity_id()),
                    self.scroll_y.clone(),
                ))
            });
        let field = if enabled {
            field
                .cursor(CursorStyle::IBeam)
                .on_mouse_down(MouseButton::Left, cx.listener(Self::on_mouse_down))
                .on_mouse_down(MouseButton::Right, cx.listener(Self::on_right_mouse_down))
                .on_mouse_up(MouseButton::Left, cx.listener(Self::on_mouse_up))
                .on_mouse_up_out(MouseButton::Left, cx.listener(Self::on_mouse_up))
        } else {
            field
                .opacity(theme::DISABLED_ALPHA)
                .on_mouse_down(MouseButton::Left, |_, window, _| window.prevent_default())
                .on_mouse_down(MouseButton::Right, |_, window, _| window.prevent_default())
        };
        div()
            .relative()
            .w_full()
            .child(field)
            .children(self.menu.as_ref().map(|(menu, _)| menu.clone()))
    }
}
