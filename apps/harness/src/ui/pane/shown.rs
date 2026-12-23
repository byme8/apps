use gpui::{AnyElement, App, Context, Entity, SharedString, Subscription, div, prelude::*, px};
use ui_kit_gpui::markdown;
use ui_kit_gpui::markdown_select::{MarkdownText, MarkdownTextEvent};
use ui_kit_gpui::theme::{palette, text};

use super::Pane;
use crate::thread::transcript::{Content, Entry, Pictures, Speaker};
use crate::ui::cards::tool_card::ToolCard;
use crate::ui::cite::sent::Sent;
use crate::ui::cite::target::Target;

const FIRST_ABOVE: f32 = 24.0;
const ENTRY_GAP: f32 = 8.0;
const TEXT_PAD: f32 = 2.0;
const TURN_GAP: f32 = 44.0;

fn is_from_user(entry: &Entry) -> bool {
    matches!(&entry.content, Content::Text(text) if text.speaker == Speaker::User)
}

fn text_pad(entry: &Entry) -> f32 {
    match &entry.content {
        Content::Text(text) if text.speaker != Speaker::User => TEXT_PAD,
        _ => 0.0,
    }
}

pub fn space_above(before: Option<&Entry>, entry: &Entry) -> f32 {
    let Some(before) = before else {
        return FIRST_ABOVE;
    };
    let gap = if is_from_user(before) || is_from_user(entry) {
        TURN_GAP
    } else {
        ENTRY_GAP
    };
    gap + text_pad(before) + text_pad(entry)
}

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
    pub fn new(entry: &Entry, cx: &mut Context<Pane>) -> Self {
        match &entry.content {
            Content::Text(text) => match text.speaker {
                Speaker::Agent => Self::reply(&text.text, cx),
                Speaker::User => Self::Sent(match &text.pictures {
                    Pictures::Read(pictures) => Sent::new(&text.text, pictures),
                    Pictures::Unread | Pictures::Reading => Sent::new(&text.text, &[]),
                }),
                Speaker::Thought | Speaker::Note => {
                    Self::Plain(text.speaker, text.text.trim_end().to_string().into())
                }
            },
            Content::Tool(tool) => Self::Tool(ToolCard::new(tool, cx)),
            Content::Plan(_) => Self::Plan,
        }
    }

    fn reply(text: &str, cx: &mut Context<Pane>) -> Self {
        let text = cx.new(|cx| {
            let mut reply = MarkdownText::new(cx).with_label("Reply");
            reply.set_blocks(markdown::parse(text), cx);
            reply
        });
        let selecting = cx.subscribe(&text, |pane, text, _: &MarkdownTextEvent, cx| {
            pane.selection_changed(Target::Reply(text.downgrade()), cx);
        });
        Self::Reply {
            text,
            _selecting: selecting,
        }
    }

    pub fn refresh(&mut self, entry: &Entry, cx: &mut Context<Pane>) {
        match (&mut *self, &entry.content) {
            (Self::Tool(card), Content::Tool(tool)) => card.refresh(tool, cx),
            (Self::Reply { text: reply, .. }, Content::Text(text))
                if text.speaker == Speaker::Agent =>
            {
                let blocks = markdown::parse(&text.text);
                reply.update(cx, |reply, cx| reply.set_blocks(blocks, cx));
            }
            _ => *self = Self::new(entry, cx),
        }
    }

    pub fn is_held(&self, cx: &App) -> bool {
        matches!(self, Self::Tool(card) if card.is_open() || card.selected_text(cx).is_some())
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
        .text_size(px(text::READING))
        .line_height(px(text::LINE_READING))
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
