use super::message::{Message, MessageId};

struct Waiting {
    message: Message,
    returned: Option<MessageId>,
    uuid: Option<String>,
    is_reworded: bool,
    was_taken: bool,
}

impl Waiting {
    fn new(message: Message) -> Self {
        Self {
            message,
            returned: None,
            uuid: None,
            is_reworded: false,
            was_taken: false,
        }
    }
}

struct Edit {
    at: usize,
    text: String,
    is_original_read: bool,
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

    pub fn ids(&self) -> impl Iterator<Item = Option<String>> {
        self.waiting.iter().map(|waiting| waiting.uuid.clone())
    }

    pub fn unsent(&self) -> Vec<Message> {
        let mut messages: Vec<Message> = self.messages().cloned().collect();
        if let Some(edit) = &self.edit {
            let waiting = &mut messages[edit.at];
            let edited = Message {
                text: edit.text.clone(),
                images: waiting.images.clone(),
                from: waiting.from.clone(),
            };
            if !edited.is_blank() {
                *waiting = edited;
            }
        }
        messages
    }

    pub fn leave_out_read(&mut self, read: &[String]) {
        let mut at = 0;
        while let Some(waiting) = self.waiting.get_mut(at) {
            let uuid = waiting.uuid.take().filter(|_| !waiting.is_reworded);
            if !uuid.is_some_and(|uuid| read.contains(&uuid)) {
                at += 1;
                continue;
            }
            let text = &waiting.message.text;
            let is_changed = |edit: &&mut Edit| edit.at == at && edit.text != *text;
            if let Some(edit) = self.edit.as_mut().filter(is_changed) {
                edit.is_original_read = true;
                at += 1;
            } else {
                self.remove(at);
            }
        }
        self.settle();
    }

    pub fn is_held(&self) -> bool {
        self.held && !self.waiting.is_empty()
    }

    pub fn editing(&self) -> Option<usize> {
        self.edit.as_ref().map(|edit| edit.at)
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

    pub fn edit(&mut self, at: usize) {
        let asked = self.messages().nth(at);
        if let Some(message) = asked.filter(|message| message.from.is_none()) {
            let text = message.text.clone();
            self.edit = Some(Edit {
                at,
                text,
                is_original_read: false,
            });
        }
    }

    pub fn type_edit(&mut self, typed: &str) {
        if let Some(edit) = &mut self.edit {
            edit.text = typed.to_string();
        }
    }

    pub fn keep(&mut self, text: &str) {
        let Some(Edit { at, .. }) = self.edit.take() else {
            return;
        };
        let waiting = &mut self.waiting[at];
        if waiting.message.text != text {
            waiting.is_reworded = true;
        }
        waiting.message.text = text.to_string();
        if waiting.message.is_blank() {
            self.waiting.remove(at);
        }
    }

    pub fn restore(&mut self) -> Option<Message> {
        let edit = self.edit.take()?;
        edit.is_original_read
            .then(|| self.waiting.remove(edit.at).message)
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
