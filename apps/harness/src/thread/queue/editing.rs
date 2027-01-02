use super::Queue;
use crate::thread::message::Message;

pub struct Edit {
    pub(super) at: usize,
    text: String,
    is_original_read: bool,
}

impl Queue {
    pub fn unsent(&self) -> Vec<Message> {
        let mut messages: Vec<Message> = self.messages().cloned().collect();
        if let Some(edit) = &self.edit {
            let waiting = &mut messages[edit.at];
            let edited = Message {
                text: edit.text.clone(),
                images: waiting.images.clone(),
                from: waiting.from.clone(),
                how: waiting.how,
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

    pub fn editing(&self) -> Option<usize> {
        self.edit.as_ref().map(|edit| edit.at)
    }

    pub fn edited(&self) -> Option<(u64, &str)> {
        let edit = self.edit.as_ref()?;
        Some((self.waiting[edit.at].key, &edit.text))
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
}
