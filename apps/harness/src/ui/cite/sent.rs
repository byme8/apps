use gpui::{AnyElement, App, SharedString, div, prelude::*, px};
use ui_kit_gpui::theme::{palette, radius, space, text};

use super::card::{card, comment_frame};
use crate::thread::citation::Citation;
use crate::thread::cited_message;

pub struct Sent {
    citations: Vec<Citation>,
    text: SharedString,
}

impl Sent {
    pub fn new(message: &str) -> Self {
        let parsed = cited_message::parse(message);
        let (citations, text) = parsed.unwrap_or_else(|| (Vec::new(), message.to_string()));
        Self {
            citations,
            text: text.trim_end().to_string().into(),
        }
    }

    pub fn render(&self, at: usize, cx: &App) -> AnyElement {
        let p = palette();
        let citations = self.citations.iter().enumerate().map(|(i, citation)| {
            let comment = (!citation.comment.is_empty()).then(|| {
                comment_frame(citation.comment.clone())
                    .text_color(p.text)
                    .into_any_element()
            });
            let id = SharedString::from(format!("sent-{at}-citation-{i}"));
            card(id, i + 1, citation, comment, cx)
        });
        let shown = !self.text.is_empty() || self.citations.is_empty();
        div()
            .w_full()
            .min_w_0()
            .flex()
            .flex_col()
            .gap(px(space::ITEM_X))
            .px(px(space::INSET_PAD))
            .py(px(space::INSET_PAD_Y))
            .rounded(px(radius::CARD))
            .bg(p.raised)
            .text_size(px(text::BODY))
            .line_height(px(text::LINE_BODY))
            .text_color(p.text)
            .children(citations)
            .when(shown, |d| {
                d.child(div().w_full().min_w_0().child(self.text.clone()))
            })
            .into_any_element()
    }
}
