use std::sync::Arc;

use gpui::{AnyElement, App, Context, Entity, Subscription, div, prelude::*, px};
use ui_kit_gpui::markdown;
use ui_kit_gpui::markdown_select::{MarkdownText, MarkdownTextEvent};
use ui_kit_gpui::theme::{palette, text};

use super::Pane;
use super::context::ContextNote;
use super::context::notes::NotesNote;
use crate::thread::topics::Told;
use crate::thread::transcript::{Content, Entry, Pictures, Speaker, Text};
use crate::ui::cards::plan::PlanCard;
use crate::ui::cards::tool_card::ToolCard;
use crate::ui::cite::sent::Sent;
use crate::ui::cite::target::Target;
use crate::ui::selectable::{selectable, selected_in};

const FIRST_ABOVE: f32 = 24.0;
const ENTRY_GAP: f32 = 8.0;
pub const TEXT_PAD: f32 = 2.0;
pub const TURN_GAP: f32 = 44.0;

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
    Plain(Speaker, Entity<MarkdownText>),
    Sent(Sent),
    Reply {
        text: Entity<MarkdownText>,
        _selecting: Subscription,
    },
    Tool(ToolCard),
    Context(ContextNote),
    Notes(NotesNote),
    Plan(PlanCard),
}

impl Shown {
    pub fn new(entry: &Entry, told: &[Told], cx: &mut Context<Pane>) -> Self {
        match &entry.content {
            Content::Text(text) if !told.is_empty() => {
                Self::Context(ContextNote::new(&text.text, told, cx))
            }
            Content::Text(text) => match text.speaker {
                Speaker::Agent => Self::reply(&text.text, entry.harness.clone(), cx),
                Speaker::User => {
                    let pictures: &[_] = match &text.pictures {
                        Pictures::Read(pictures) => pictures,
                        Pictures::Unread | Pictures::Reading => &[],
                    };
                    Self::Sent(Sent::new(&text.text, pictures, text.from.clone(), cx))
                }
                Speaker::Notes => {
                    NotesNote::new(&text.text, cx).map_or_else(|| Self::said(text, cx), Self::Notes)
                }
                Speaker::Thought | Speaker::Note | Speaker::Context | Speaker::Break => {
                    Self::said(text, cx)
                }
            },
            Content::Tool(tool) => Self::Tool(ToolCard::new(tool, cx)),
            Content::Plan(steps) => Self::Plan(PlanCard::new(steps, cx)),
        }
    }

    fn said(text: &Text, cx: &mut Context<Pane>) -> Self {
        let shown = selectable(label(text.speaker), text.text.trim_end(), cx);
        Self::Plain(text.speaker, shown)
    }

    fn reply(text: &str, harness: Arc<str>, cx: &mut Context<Pane>) -> Self {
        let text = cx.new(|cx| {
            let mut reply = MarkdownText::new(cx).with_label("Reply");
            reply.set_blocks(markdown::parse(text), cx);
            reply
        });
        let selecting = cx.subscribe(&text, move |pane, text, _: &MarkdownTextEvent, cx| {
            let by = pane.thread.names().of(&harness).to_string();
            let text = text.downgrade();
            pane.selection_changed(Target::Reply { text, by }, cx);
        });
        Self::Reply {
            text,
            _selecting: selecting,
        }
    }

    pub fn refresh(&mut self, entry: &Entry, told: &[Told], cx: &mut Context<Pane>) {
        match (&mut *self, &entry.content) {
            (Self::Context(_) | Self::Notes(_), _) => {}
            (Self::Tool(card), Content::Tool(tool)) => card.refresh(tool, cx),
            (Self::Reply { text: reply, .. }, Content::Text(text))
                if text.speaker == Speaker::Agent =>
            {
                let blocks = markdown::parse(&text.text);
                reply.update(cx, |reply, cx| reply.set_blocks(blocks, cx));
            }
            (Self::Plain(speaker, shown), Content::Text(text)) if *speaker == text.speaker => {
                let text = text.text.trim_end().to_string();
                shown.update(cx, |shown, cx| shown.set_plain(text, cx));
            }
            (Self::Plan(plan), Content::Plan(steps)) => plan.refresh(steps, cx),
            (Self::Sent(old), Content::Text(_)) => {
                let mut new = Self::new(entry, told, cx);
                if let Self::Sent(new) = &mut new {
                    new.keep_texts_of(old, cx);
                }
                *self = new;
            }
            _ => *self = Self::new(entry, told, cx),
        }
    }

    pub fn is_held(&self, cx: &App) -> bool {
        match self {
            Self::Tool(card) => card.is_open() || card.selected_text(cx).is_some(),
            Self::Context(note) => note.is_open(),
            Self::Notes(note) => note.is_open(),
            Self::Plain(..) | Self::Sent(_) | Self::Reply { .. } | Self::Plan(_) => false,
        }
    }

    pub fn toggle(&mut self) -> bool {
        match self {
            Self::Tool(card) => card.toggle(),
            Self::Context(note) => note.toggle(),
            Self::Notes(note) => note.toggle(),
            Self::Plain(..) | Self::Sent(_) | Self::Reply { .. } | Self::Plan(_) => {
                return false;
            }
        }
        true
    }

    pub fn selected_text(&self, cx: &App) -> Option<String> {
        match self {
            Self::Reply { text, .. } => text.read(cx).selected_text(),
            Self::Tool(card) => card.selected_text(cx),
            Self::Context(note) => note.selected_text(cx),
            Self::Notes(note) => note.selected_text(cx),
            Self::Plain(_, text) => text.read(cx).selected_text(),
            Self::Sent(sent) => selected_in(sent.texts(), cx),
            Self::Plan(plan) => selected_in(plan.texts(), cx),
        }
    }
}

fn label(speaker: Speaker) -> &'static str {
    match speaker {
        Speaker::Thought => "Thinking",
        Speaker::User | Speaker::Agent => "Text",
        Speaker::Note | Speaker::Context | Speaker::Notes | Speaker::Break => "Note",
    }
}

pub fn plain(speaker: Speaker, shown: Entity<MarkdownText>) -> AnyElement {
    let p = palette();
    let plain = div()
        .w_full()
        .text_size(px(text::READING))
        .line_height(px(text::LINE_READING))
        .child(shown);
    match speaker {
        Speaker::Note | Speaker::Context | Speaker::Notes | Speaker::Break => plain
            .text_size(px(text::SMALL))
            .line_height(px(text::LINE_SMALL)),
        Speaker::User | Speaker::Agent | Speaker::Thought => plain,
    }
    .text_color(p.text_dim)
    .into_any_element()
}
