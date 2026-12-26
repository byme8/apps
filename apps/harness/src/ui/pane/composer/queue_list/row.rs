use gpui::{Context, Entity, SharedString, Subscription, prelude::*};
use ui_kit_gpui::text_field::{TextField, TextFieldEvent};

use super::{QueueEvent, QueueList};
use crate::harness::names::Names;
use crate::thread::cited_message;
use crate::thread::message::Message;

const EDITED_LINES: usize = 6;

pub struct Row {
    pub text: SharedString,
    pub attached: Option<SharedString>,
}

fn counted(count: usize, one: &str) -> Option<String> {
    match count {
        0 => None,
        1 => Some(format!("1 {one}")),
        _ => Some(format!("{count} {one}s")),
    }
}

impl Row {
    pub fn new(message: &Message, names: &Names) -> Self {
        let parsed = cited_message::parse(&message.text);
        let (citations, text) = match &parsed {
            Some((citations, text)) => (citations.len(), text),
            None => (0, &message.text),
        };
        let sender = message.from.as_ref();
        let attached: Vec<_> = [
            sender.map(|sender| format!("From \u{201C}{}\u{201D}", names.sender(sender))),
            counted(citations, "citation"),
            counted(message.images.len(), "image"),
        ]
        .into_iter()
        .flatten()
        .collect();
        Self {
            text: text.trim().to_string().into(),
            attached: (!attached.is_empty()).then(|| attached.join(", ").into()),
        }
    }
}

pub struct Edited {
    pub field: Entity<TextField>,
    _events: Subscription,
}

impl Edited {
    pub fn new(message: &Message, cx: &mut Context<QueueList>) -> Self {
        let text = message.text.clone();
        let field = cx.new(|cx| {
            TextField::new(cx)
                .multiline(1, EDITED_LINES)
                .submit_on_enter()
                .with_text(text)
                .with_label("Waiting message")
        });
        let events = cx.subscribe(&field, |_, field, event, cx| match event {
            TextFieldEvent::Submit => {
                let text = field.read(cx).text().to_string();
                cx.emit(QueueEvent::Keep(text));
            }
            TextFieldEvent::Cancel => cx.emit(QueueEvent::Restore),
            TextFieldEvent::Changed => {
                let text = field.read(cx).text().to_string();
                cx.emit(QueueEvent::Typed(text));
            }
        });
        Self {
            field,
            _events: events,
        }
    }
}
