use super::draft::joined;
use super::{Talk, Told};
use crate::link::compose::message_box::{BoxAct, Goes, KeptImage, MessageBox};
use crate::link::intent::Typed;
use crate::thread::message::SendMode;

impl Talk {
    pub fn compose(&mut self, act: BoxAct) {
        match act {
            BoxAct::Upload { number } => self.upload_announced(number),
            BoxAct::GiveUpUpload { number } => self.upload_given_up(number),
            BoxAct::RemoveImage { name } => self.remove_image(&name),
            BoxAct::Inserted { number, typed } => self.inserted(number, typed),
            BoxAct::SearchFiles { number, typed } => self.search_files(number, typed),
            BoxAct::SetOption { option, worth } => self.set_option(&option, worth),
            act => self.queue_act(act),
        }
    }

    fn inserted(&mut self, number: u32, typed: Typed) {
        self.draft.has_inserted(number);
        self.typed(typed.composed, typed.text);
    }

    pub fn let_go_inserts(&mut self) {
        if self.draft.let_go_inserts() {
            self.unsent_changed();
        }
    }

    pub(super) fn unsent_text(&self) -> String {
        let draft = self.draft.with_inserts();
        joined(self.parked.texts().chain([draft.as_str()]))
    }

    fn goes(&self) -> Goes {
        let waits = !self.takes_message() && self.thread.is_busy();
        match self.thread.mode_for(&self.draft.with_inserts()) {
            _ if !waits => Goes::Now,
            SendMode::Queue => Goes::Queue,
            SendMode::Steer => Goes::Steer,
        }
    }

    fn can_send(&self) -> bool {
        let is_shown = self.copy.is_shown();
        self.takes_message() || self.copy.is_reading() || is_shown && self.thread.is_busy()
    }

    pub fn message_box(&self) -> MessageBox {
        let images = self.in_box.kept().iter();
        let refusal = self.refusal_of_box();
        let steers = self.thread.offers_steering();
        MessageBox {
            images: images
                .map(|image| KeptImage {
                    name: image.0.clone(),
                    address: self.pictures.address_of(image),
                })
                .collect(),
            is_adding: self.in_box.jobs().adds_image(),
            settled: self.in_box.jobs().settled(),
            problem: self.in_box.problem().map(str::to_string),
            can_send: refusal.is_none() && self.can_send(),
            refusal,
            inserts: self.draft.inserts().to_vec(),
            is_busy: self.thread.is_busy(),
            goes: self.goes(),
            send_mode: steers.then(|| self.thread.send_mode().into()),
            queue: self.waiting(),
        }
    }

    pub(super) fn unsent_changed(&mut self) {
        self.tell(Told::UnsentChanged);
    }
}
