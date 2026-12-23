use std::ops::Range;

use gpui::{Context, Window};

use crate::text_field::TextField;
use crate::text_field_history::EditKind;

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

    fn character_start(&self, offset: usize) -> usize {
        (0..=offset.min(self.content.len()))
            .rev()
            .find(|&at| self.content.is_char_boundary(at))
            .unwrap_or(0)
    }
}
