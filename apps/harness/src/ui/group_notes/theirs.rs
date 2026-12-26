use gpui::{Context, Entity, ScrollHandle, SharedString, prelude::*};
use ui_kit_gpui::markdown;
use ui_kit_gpui::markdown_select::MarkdownText;

use super::NotesEditor;
use crate::store::record::GroupRecord;

pub struct Theirs {
    pub sentence: SharedString,
    pub text: Option<Entity<MarkdownText>>,
    pub scroll: ScrollHandle,
}

impl Theirs {
    pub fn of(group: &GroupRecord, cx: &mut Context<NotesEditor>) -> Self {
        let by = group.notes_by.as_ref();
        let by = by.map_or_else(
            || "The user".to_string(),
            |by| format!("\u{201C}{}\u{201D}", by.title),
        );
        let is_removed = group.notes.is_empty();
        let sentence = if is_removed {
            format!("{by} removed these notes while you were writing.")
        } else {
            format!("{by} changed these notes while you were writing:")
        };
        let text = (!is_removed).then(|| {
            let blocks = markdown::parse(&group.notes);
            cx.new(|cx| {
                let mut text = MarkdownText::new(cx).with_label("Their notes");
                text.set_blocks(blocks, cx);
                text
            })
        });
        Self {
            sentence: sentence.into(),
            text,
            scroll: ScrollHandle::new(),
        }
    }
}
