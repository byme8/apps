use std::ops::Range;

use gpui::{Context, Window};

use crate::copied_line::copied_line;
use crate::text_field::TextField;
use crate::text_field_history::EditKind;
use crate::text_field_rows::{line_end, line_start};

impl TextField {
    pub fn cursor(&self) -> usize {
        self.cursor_offset()
    }

    pub fn replace(
        &mut self,
        range: Range<usize>,
        text: &str,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let end = self.character_start(range.end);
        let start = self.character_start(range.start).min(end);
        self.marked_range = None;
        self.edit_range(start..end, text, EditKind::Other, window, cx);
    }

    pub(crate) fn has_line(&self) -> bool {
        self.is_multiline() && !self.content.is_empty()
    }

    pub(crate) fn copy_line(&self, cx: &mut Context<Self>) -> bool {
        if self.has_line() {
            let cursor = self.cursor_offset();
            let line =
                &self.content[line_start(&self.content, cursor)..line_end(&self.content, cursor)];
            cx.write_to_clipboard(copied_line(line));
        }
        self.has_line()
    }

    pub(crate) fn paste_above(&mut self, line: &str, window: &mut Window, cx: &mut Context<Self>) {
        let cursor = self.cursor_offset();
        let start = line_start(&self.content, cursor);
        self.edit_range(start..start, line, EditKind::Other, window, cx);
        self.move_to(cursor + line.len(), window, cx);
    }

    pub(crate) fn whole_line(&self) -> Range<usize> {
        let start = line_start(&self.content, self.cursor_offset());
        let end = line_end(&self.content, self.cursor_offset());
        if end < self.content.len() {
            start..end + 1
        } else {
            start.saturating_sub(1)..end
        }
    }

    fn character_start(&self, offset: usize) -> usize {
        (0..=offset.min(self.content.len()))
            .rev()
            .find(|&at| self.content.is_char_boundary(at))
            .unwrap_or(0)
    }
}
