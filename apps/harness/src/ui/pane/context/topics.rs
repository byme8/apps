use gpui::{App, Context, Div, Entity, SharedString, div, prelude::*, px};
use ui_kit_gpui::markdown;
use ui_kit_gpui::markdown_select::MarkdownText;
use ui_kit_gpui::theme::{self, palette, text};

use crate::thread::topics::{Got, Told, listed};
use crate::ui::pane::Pane;

pub struct OpenTopic {
    title: SharedString,
    about: SharedString,
    text: Option<Entity<MarkdownText>>,
}

fn about(told: &Told) -> String {
    let got = match told.got {
        Got::Whole => "Word for word",
        Got::Text => "Compacted",
        Got::Mention => "A short mention",
        Got::Counted => "Only counted",
    };
    let is_one = matches!(told.ranges.as_slice(), [range] if range.from == range.to);
    let word = if is_one { "Entry" } else { "Entries" };
    format!("{word} {} · {got}", listed(&told.ranges))
}

pub fn small(shown: impl Into<SharedString>) -> Div {
    div()
        .w_full()
        .text_size(px(text::SMALL))
        .line_height(px(text::LINE_SMALL))
        .text_color(palette().text_dim)
        .child(shown.into())
}

impl OpenTopic {
    pub fn new(told: &Told, cx: &mut Context<Pane>) -> Self {
        let blocks = (!told.text.is_empty()).then(|| markdown::parse(&told.text));
        let label = told.title.clone();
        Self {
            title: told.title.clone().into(),
            about: about(told).into(),
            text: blocks.map(|blocks| {
                cx.new(|cx| {
                    let mut text = MarkdownText::new(cx).with_label(label);
                    text.set_blocks(blocks, cx);
                    text
                })
            }),
        }
    }

    pub fn selected_text(&self, cx: &App) -> Option<String> {
        self.text.as_ref()?.read(cx).selected_text()
    }

    pub fn render(&self) -> Div {
        let title = div()
            .w_full()
            .text_size(px(text::READING))
            .line_height(px(text::LINE_READING))
            .font_weight(theme::MEDIUM)
            .text_color(palette().text)
            .child(self.title.clone());
        div()
            .w_full()
            .min_w_0()
            .flex()
            .flex_col()
            .child(title)
            .child(small(self.about.clone()))
            .children(self.text.clone())
    }
}
