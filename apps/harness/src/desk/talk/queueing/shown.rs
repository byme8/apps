use crate::desk::talk::Talk;
use crate::harness::names::Names;
use crate::link::compose::message_box::{Editing, Waiting, WaitingMessage};
use crate::thread::cited_message;
use crate::thread::message::Message;

const LONGEST: usize = 400;
const HELD: &str = "Nothing is sent until you press Send next.";
const HELD_FROM_AGENT: &str = "This goes out when you press Send next, or after your next message.";
const HELD_TAKEN: &str =
    "The agent may have got this before it broke off. Send next sends it again.";

fn counted(count: usize, one: &str) -> Option<String> {
    match count {
        0 => None,
        1 => Some(format!("1 {one}")),
        _ => Some(format!("{count} {one}s")),
    }
}

fn shown(key: u64, message: &Message, names: &Names, can_edit: bool) -> WaitingMessage {
    let parsed = cited_message::parse(&message.text);
    let (citations, text) = match &parsed {
        Some((citations, text)) => (citations.len(), text),
        None => (0, &message.text),
    };
    let sender = message.from.as_ref();
    let about = [
        sender.map(|sender| format!("From \u{201C}{}\u{201D}", names.sender(sender))),
        counted(citations, "citation"),
        counted(message.images.len(), "image"),
    ];
    let about: Vec<String> = about.into_iter().flatten().collect();
    WaitingMessage {
        key,
        text: text.trim().chars().take(LONGEST).collect(),
        about: (!about.is_empty()).then(|| about.join(", ")),
        can_edit,
    }
}

impl Talk {
    fn why_held(&self) -> Option<String> {
        let queue = self.thread.queue();
        let is_held = queue.is_held() && !self.is_waiting();
        let first = queue.messages().next().filter(|_| is_held)?;
        let why = if queue.starts_with_taken() {
            HELD_TAKEN
        } else if first.from.is_some() {
            HELD_FROM_AGENT
        } else {
            HELD
        };
        Some(why.to_string())
    }

    pub fn waiting(&self) -> Waiting {
        let queue = self.thread.queue();
        let names = self.thread.names();
        let messages = queue.keyed();
        let messages = messages.map(|(key, m)| shown(key, m, names, self.can_edit(key)));
        Waiting {
            messages: messages.collect(),
            is_held: queue.is_held() && !self.is_waiting(),
            why: self.why_held(),
            refusal: self.refusal_of_queue(),
            editing: queue.edited().map(|(key, text)| Editing {
                key,
                text: text.to_string(),
            }),
            has_steering: self.thread.offers_steering() && !self.is_waiting(),
            can_steer: self.thread.can_steer(),
            can_send_next: self.can_send_next(),
        }
    }
}
