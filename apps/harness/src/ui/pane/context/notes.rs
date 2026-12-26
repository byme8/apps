use gpui::{AnyElement, App, Context, Entity, SharedString, div, prelude::*, px};
use ui_kit_gpui::markdown;
use ui_kit_gpui::markdown_select::MarkdownText;

use super::{BELOW, TEXT_INSET, TOPIC_GAP, head};
use crate::ui::pane::Pane;

const LABEL: &str = "Group notes";

pub struct NotesNote {
    line: SharedString,
    text: Entity<MarkdownText>,
    is_open: bool,
}

impl NotesNote {
    pub fn new(shown: &str, cx: &mut Context<Pane>) -> Option<Self> {
        let (line, notes) = shown.split_once("\n\n")?;
        let blocks = markdown::parse(notes);
        Some(Self {
            line: line.to_string().into(),
            text: cx.new(|cx| {
                let mut text = MarkdownText::new(cx).with_label(LABEL);
                text.set_blocks(blocks, cx);
                text
            }),
            is_open: false,
        })
    }

    pub fn is_open(&self) -> bool {
        self.is_open
    }

    pub fn toggle(&mut self) {
        self.is_open = !self.is_open;
    }

    pub fn selected_text(&self, cx: &App) -> Option<String> {
        self.text.read(cx).selected_text()
    }

    pub fn render(&self, at: usize, cx: &mut Context<Pane>) -> AnyElement {
        let opened = self.is_open.then(|| {
            div()
                .w_full()
                .min_w_0()
                .px(px(TEXT_INSET))
                .pt(px(TOPIC_GAP))
                .pb(px(BELOW))
                .child(self.text.clone())
        });
        div()
            .w_full()
            .min_w_0()
            .flex()
            .flex_col()
            .child(head(at, &self.line, self.is_open, cx))
            .children(opened)
            .into_any_element()
    }
}
