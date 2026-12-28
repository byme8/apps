mod editing;

use std::sync::atomic::{AtomicU64, Ordering};

use super::message::{Message, MessageId};
use editing::Edit;

static LAST_KEY: AtomicU64 = AtomicU64::new(0);

struct Waiting {
    key: u64,
    message: Message,
    returned: Option<MessageId>,
    uuid: Option<String>,
    is_reworded: bool,
    was_taken: bool,
}

impl Waiting {
    fn new(message: Message) -> Self {
        Self {
            key: LAST_KEY.fetch_add(1, Ordering::Relaxed) + 1,
            message,
            returned: None,
            uuid: None,
            is_reworded: false,
            was_taken: false,
        }
    }
}

#[derive(Default)]
pub struct Queue {
    waiting: Vec<Waiting>,
    held: bool,
    edit: Option<Edit>,
}

impl Queue {
    pub fn kept(messages: Vec<Message>, ids: Vec<Option<String>>) -> Self {
        let ids = ids.into_iter().chain(std::iter::repeat(None));
        let waiting: Vec<Waiting> = messages
            .into_iter()
            .zip(ids)
            .filter(|(message, _)| !message.is_blank())
            .map(|(message, uuid)| Waiting {
                uuid,
                ..Waiting::new(message)
            })
            .collect();
        Self {
            held: !waiting.is_empty(),
            waiting,
            edit: None,
        }
    }

    pub fn recover(&mut self, steered: Vec<(String, Message)>) {
        let mut missing = Vec::new();
        for (uuid, message) in steered {
            let of_message = |waiting: &&mut Waiting| waiting.uuid.as_ref() == Some(&uuid);
            match self.waiting.iter_mut().find(of_message) {
                Some(waiting) => waiting.is_reworded = waiting.message != message,
                None => missing.push(Waiting {
                    uuid: Some(uuid),
                    ..Waiting::new(message)
                }),
            }
        }
        self.held |= !missing.is_empty();
        if let Some(edit) = &mut self.edit {
            edit.at += missing.len();
        }
        self.waiting.splice(..0, missing);
    }

    pub fn messages(&self) -> impl Iterator<Item = &Message> {
        self.waiting.iter().map(|waiting| &waiting.message)
    }

    pub fn keyed(&self) -> impl Iterator<Item = (u64, &Message)> {
        self.waiting.iter().map(|w| (w.key, &w.message))
    }

    pub fn at_key(&self, key: u64) -> Option<usize> {
        self.waiting.iter().position(|waiting| waiting.key == key)
    }

    pub fn ids(&self) -> impl Iterator<Item = Option<String>> {
        self.waiting.iter().map(|waiting| waiting.uuid.clone())
    }

    pub fn is_held(&self) -> bool {
        self.held && !self.waiting.is_empty()
    }

    pub fn has_ready(&self) -> bool {
        !self.waiting.is_empty() && self.editing() != Some(0)
    }

    pub fn push(&mut self, message: Message) {
        self.settle();
        self.waiting.push(Waiting::new(message));
    }

    pub fn push_held(&mut self, message: Message) {
        self.held = true;
        self.waiting.push(Waiting::new(message));
    }

    pub fn put_first(&mut self, message: Message) {
        self.held = true;
        self.waiting.insert(0, Waiting::new(message));
        if let Some(edit) = &mut self.edit {
            edit.at += 1;
        }
    }

    pub fn put_first_taken(&mut self, message: Message) {
        self.put_first(message);
        self.waiting[0].was_taken = true;
    }

    pub fn starts_with_taken(&self) -> bool {
        let is_in_doubt = |first: &Waiting| first.uuid.is_some() && first.message.from.is_some();
        self.waiting
            .first()
            .is_some_and(|first| first.was_taken || is_in_doubt(first))
    }

    pub fn put_back(&mut self, id: MessageId, message: Message, uuid: Option<String>) {
        let is_before = |waiting: &&Waiting| waiting.returned.is_some_and(|other| other.0 < id.0);
        let at = self.waiting.iter().take_while(is_before).count();
        self.waiting.insert(
            at,
            Waiting {
                returned: Some(id),
                uuid,
                ..Waiting::new(message)
            },
        );
        if let Some(edit) = &mut self.edit {
            edit.at += usize::from(edit.at >= at);
        }
    }

    pub fn take_first(&mut self) -> Option<Message> {
        if self.held || !self.has_ready() {
            return None;
        }
        self.remove(0)
    }

    pub fn remove(&mut self, at: usize) -> Option<Message> {
        if at >= self.waiting.len() {
            return None;
        }
        self.edit.take_if(|edit| edit.at == at);
        if let Some(edit) = &mut self.edit {
            edit.at -= usize::from(edit.at > at);
        }
        Some(self.waiting.remove(at).message)
    }

    pub fn hold(&mut self) {
        self.held = true;
    }

    pub fn release(&mut self) {
        self.held = false;
    }

    pub fn settle(&mut self) {
        self.held &= !self.waiting.is_empty();
    }
}
