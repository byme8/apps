use gpui::{
    App, Context, Div, EntityInputHandler, KeyBinding, Stateful, Window, actions, prelude::*,
};

use crate::text_field::{KEY_CONTEXT, Left, Right, SelectEnd, SelectHome, TextField};
use crate::text_field_history::EditKind;
use crate::text_field_multiline::{LineDown, LineUp};
use crate::text_field_rows::{line_end, line_start};
use crate::text_field_word::{
    next_word_end, next_word_start, previous_word_start, previous_word_stop,
};

actions!(
    ui_kit_text_field,
    [
        RowStart,
        RowEnd,
        DeleteToRowStart,
        LineStart,
        LineEnd,
        SelectLineStart,
        SelectLineEnd,
        TextStart,
        TextEnd,
        SelectTextStart,
        SelectTextEnd,
        PageUp,
        PageDown,
        SelectPageUp,
        SelectPageDown,
    ]
);

pub(crate) fn bind_keys(cx: &mut App) {
    let multiline = format!("{KEY_CONTEXT} && multiline");
    let area = Some(multiline.as_str());
    let mac = cfg!(target_os = "macos");
    let pick = |on_mac: &'static str, elsewhere: &'static str| if mac { on_mac } else { elsewhere };
    cx.bind_keys([
        KeyBinding::new("pageup", PageUp, area),
        KeyBinding::new("pagedown", PageDown, area),
        KeyBinding::new("shift-pageup", SelectPageUp, area),
        KeyBinding::new("shift-pagedown", SelectPageDown, area),
        KeyBinding::new(pick("cmd-up", "ctrl-home"), TextStart, area),
        KeyBinding::new(pick("cmd-down", "ctrl-end"), TextEnd, area),
        KeyBinding::new(
            pick("cmd-shift-up", "ctrl-shift-home"),
            SelectTextStart,
            area,
        ),
        KeyBinding::new(
            pick("cmd-shift-down", "ctrl-shift-end"),
            SelectTextEnd,
            area,
        ),
    ]);
    if mac {
        let any = Some(KEY_CONTEXT);
        cx.bind_keys([
            KeyBinding::new("cmd-left", RowStart, any),
            KeyBinding::new("cmd-right", RowEnd, any),
            KeyBinding::new("cmd-shift-left", SelectHome, any),
            KeyBinding::new("cmd-shift-right", SelectEnd, any),
            KeyBinding::new("cmd-backspace", DeleteToRowStart, any),
            KeyBinding::new("ctrl-a", LineStart, area),
            KeyBinding::new("ctrl-e", LineEnd, area),
            KeyBinding::new("ctrl-shift-a", SelectLineStart, area),
            KeyBinding::new("ctrl-shift-e", SelectLineEnd, area),
            KeyBinding::new("ctrl-b", Left, area),
            KeyBinding::new("ctrl-f", Right, area),
            KeyBinding::new("ctrl-p", LineUp, area),
            KeyBinding::new("ctrl-n", LineDown, area),
        ]);
    }
}

impl TextField {
    pub(crate) fn navigation(
        &self,
        field: Stateful<Div>,
        multiline: bool,
        cx: &mut Context<Self>,
    ) -> Stateful<Div> {
        let field = field
            .on_action(cx.listener(|f, _: &RowStart, window, cx| f.go_row_start(false, window, cx)))
            .on_action(cx.listener(|f, _: &RowEnd, window, cx| f.go_row_end(false, window, cx)))
            .on_action(cx.listener(Self::delete_to_row_start));
        if !multiline {
            return field;
        }
        field
            .on_action(cx.listener(|f, _: &LineStart, window, cx| {
                f.go(line_start(&f.content, f.cursor_offset()), false, window, cx)
            }))
            .on_action(cx.listener(|f, _: &LineEnd, window, cx| {
                f.go(line_end(&f.content, f.cursor_offset()), false, window, cx)
            }))
            .on_action(cx.listener(|f, _: &SelectLineStart, window, cx| {
                f.go(line_start(&f.content, f.cursor_offset()), true, window, cx)
            }))
            .on_action(cx.listener(|f, _: &SelectLineEnd, window, cx| {
                f.go(line_end(&f.content, f.cursor_offset()), true, window, cx)
            }))
            .on_action(cx.listener(|f, _: &TextStart, window, cx| f.go(0, false, window, cx)))
            .on_action(cx.listener(|f, _: &SelectTextStart, window, cx| f.go(0, true, window, cx)))
            .on_action(
                cx.listener(|f, _: &TextEnd, window, cx| f.go(f.content.len(), false, window, cx)),
            )
            .on_action(cx.listener(|f, _: &SelectTextEnd, window, cx| {
                f.go(f.content.len(), true, window, cx)
            }))
            .on_action(cx.listener(|f, _: &PageUp, window, cx| {
                f.step_line(-f.page_rows(), false, window, cx)
            }))
            .on_action(cx.listener(|f, _: &PageDown, window, cx| {
                f.step_line(f.page_rows(), false, window, cx)
            }))
            .on_action(cx.listener(|f, _: &SelectPageUp, window, cx| {
                f.step_line(-f.page_rows(), true, window, cx)
            }))
            .on_action(cx.listener(|f, _: &SelectPageDown, window, cx| {
                f.step_line(f.page_rows(), true, window, cx)
            }))
    }

    pub(crate) fn go(&mut self, to: usize, select: bool, window: &Window, cx: &mut Context<Self>) {
        if select {
            self.select_to(to, window, cx);
        } else {
            self.move_to(to, window, cx);
        }
    }

    pub(crate) fn go_row_start(&mut self, select: bool, window: &Window, cx: &mut Context<Self>) {
        let (start, end, _) = self.row_around_caret(window);
        let row = &self.content[start..end];
        let text_start = if self.is_multiline() && !row.trim_start().is_empty() {
            start + row.len() - row.trim_start().len()
        } else {
            start
        };
        let to = if self.cursor_offset() == text_start {
            start
        } else {
            text_start
        };
        self.go(to, select, window, cx);
    }

    pub(crate) fn go_row_end(&mut self, select: bool, window: &Window, cx: &mut Context<Self>) {
        let (_, end, wraps) = self.row_around_caret(window);
        self.go(end, select, window, cx);
        self.row_end = wraps.then_some(end);
    }

    pub(crate) fn is_at_row_end(&self) -> bool {
        self.row_end == Some(self.cursor_offset())
    }

    pub(crate) fn word_left_of_caret(&self) -> usize {
        if self.is_multiline() {
            previous_word_stop(&self.content, self.cursor_offset())
        } else {
            previous_word_start(&self.content, self.cursor_offset())
        }
    }

    pub(crate) fn word_right_of_caret(&self) -> usize {
        if self.is_multiline() {
            next_word_end(&self.content, self.cursor_offset())
        } else {
            next_word_start(&self.content, self.cursor_offset())
        }
    }

    fn row_around_caret(&self, window: &Window) -> (usize, usize, bool) {
        if !self.is_multiline() || self.content.is_empty() {
            return (0, self.content.len(), false);
        }
        let cursor = self.cursor_offset();
        self.current_wrap(window)
            .and_then(|wrapped| {
                let row = wrapped
                    .rows
                    .get(wrapped.row_at(cursor, self.is_at_row_end()))?;
                Some((row.start, row.end, !row.last))
            })
            .unwrap_or_else(|| {
                (
                    line_start(&self.content, cursor),
                    line_end(&self.content, cursor),
                    false,
                )
            })
    }

    fn page_rows(&self) -> isize {
        let shown = self
            .last_bounds
            .as_ref()
            .zip(self.wrapped.as_ref())
            .map_or(1.0, |(bounds, wrapped)| {
                bounds.size.height / wrapped.line_height
            });
        (shown.round() as isize - 1).max(1)
    }

    fn delete_to_row_start(
        &mut self,
        _: &DeleteToRowStart,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if !self.selected_range.is_empty() || self.marked_range.is_some() {
            self.replace_text_in_range(None, "", window, cx);
            return;
        }
        let cursor = self.cursor_offset();
        let (row_start, _, _) = self.row_around_caret(window);
        let start = if row_start == cursor {
            self.previous_boundary(cursor)
        } else {
            row_start
        };
        if start != cursor {
            self.edit_range(start..cursor, "", EditKind::Other, window, cx);
        }
    }
}
