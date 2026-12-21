use gpui::{AnyElement, App, Context, Entity, SharedString, Subscription, div, prelude::*, px};
use ui_kit_gpui::markdown;
use ui_kit_gpui::markdown_select::{MarkdownText, MarkdownTextEvent};
use ui_kit_gpui::theme::{palette, text};

use super::cards::tool_card::ToolCard;
use super::cite::sent::Sent;
use super::cite::target::Target;
use super::shell::Shell;
use crate::thread::Thread;
use crate::thread::transcript::{Content, Entry, Speaker};

pub enum Shown {
    Plain(Speaker, SharedString),
    Sent(Sent),
    Reply {
        text: Entity<MarkdownText>,
        _selecting: Subscription,
    },
    Tool(ToolCard),
    Plan,
}

impl Shown {
    pub fn new(entry: &Entry, thread: &Thread, cx: &mut Context<Shell>) -> Self {
        match &entry.content {
            Content::Text(text) => match text.speaker {
                Speaker::Agent => Self::reply(&text.text, cx),
                Speaker::User => Self::Sent(Sent::new(&text.text)),
                Speaker::Thought | Speaker::Note => {
                    Self::Plain(text.speaker, text.text.trim_end().to_string().into())
                }
            },
            Content::Tool(tool) => Self::Tool(ToolCard::new(tool, &thread.requested(&tool.id), cx)),
            Content::Plan(_) => Self::Plan,
        }
    }

    fn reply(text: &str, cx: &mut Context<Shell>) -> Self {
        let text = cx.new(|cx| {
            let mut reply = MarkdownText::new(cx).with_label("Reply");
            reply.set_blocks(markdown::parse(text), cx);
            reply
        });
        let selecting = cx.subscribe(&text, |shell, text, _: &MarkdownTextEvent, cx| {
            shell.selection_changed(Target::Reply(text.downgrade()), cx);
        });
        Self::Reply {
            text,
            _selecting: selecting,
        }
    }

    pub fn refresh(&mut self, entry: &Entry, thread: &Thread, cx: &mut Context<Shell>) {
        match (&mut *self, &entry.content) {
            (Self::Tool(card), Content::Tool(tool)) => {
                card.refresh(tool, &thread.requested(&tool.id), cx);
            }
            (Self::Reply { text: reply, .. }, Content::Text(text))
                if text.speaker == Speaker::Agent =>
            {
                let blocks = markdown::parse(&text.text);
                reply.update(cx, |reply, cx| reply.set_blocks(blocks, cx));
            }
            _ => *self = Self::new(entry, thread, cx),
        }
    }

    pub fn selected_text(&self, cx: &App) -> Option<String> {
        match self {
            Self::Reply { text, .. } => text.read(cx).selected_text(),
            Self::Tool(card) => card.selected_text(cx),
            Self::Plain(..) | Self::Sent(_) | Self::Plan => None,
        }
    }
}

pub fn plain(speaker: Speaker, shown: SharedString) -> AnyElement {
    let p = palette();
    let plain = div()
        .w_full()
        .text_size(px(text::BODY))
        .line_height(px(text::LINE_BODY))
        .child(shown);
    match speaker {
        Speaker::Note => plain
            .text_size(px(text::SMALL))
            .line_height(px(text::LINE_SMALL)),
        Speaker::User | Speaker::Agent | Speaker::Thought => plain,
    }
    .text_color(p.text_dim)
    .into_any_element()
}
