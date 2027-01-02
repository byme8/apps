use crate::desk::talk::by_guest::Way;
use crate::desk::talk::Talk;
use crate::desk::talk::citing::put_together;
use crate::desk::talk::images::jobs::JobId;
use crate::link::compose::message_box::SendMode as Asked;
use crate::thread::citation::Citation;
use crate::thread::message::{ImageFile, Message, SendMode};

pub(in crate::desk::talk) struct Waits {
    message: Message,
    citations: Vec<Citation>,
    jobs: Vec<JobId>,
    is_refused: bool,
}

#[derive(Default)]
pub struct Parked(Vec<Waits>);

impl Message {
    pub fn mention(&mut self, mentions: &[String]) {
        for mention in mentions {
            if !self.text.is_empty() && !self.text.ends_with(char::is_whitespace) {
                self.text.push(' ');
            }
            self.text.push_str(mention);
        }
    }
}

impl Parked {
    pub fn texts(&self) -> impl Iterator<Item = &str> {
        self.0.iter().map(|waits| waits.message.text.as_str())
    }

    pub fn citations(&self) -> impl Iterator<Item = &Citation> {
        self.0.iter().flat_map(|waits| &waits.citations)
    }

    pub fn images(&self) -> impl Iterator<Item = &ImageFile> {
        self.0.iter().flat_map(|waits| &waits.message.images)
    }

    pub fn is_empty(&self) -> bool {
        self.0.is_empty()
    }

    pub fn holding(&mut self, job: JobId) -> Option<&mut Message> {
        let mut waiting = self.0.iter_mut();
        let holder = waiting.find(|waits| waits.jobs.contains(&job));
        holder.map(|waits| &mut waits.message)
    }

    pub fn end(&mut self, job: JobId, is_refused: bool) {
        for waits in &mut self.0 {
            if waits.jobs.contains(&job) {
                waits.jobs.retain(|awaited| *awaited != job);
                waits.is_refused |= is_refused;
            }
        }
    }

    fn take_first(&mut self) -> Option<Waits> {
        let is_ready = self.0.first().is_some_and(|first| first.jobs.is_empty());
        is_ready.then(|| self.0.remove(0))
    }
}

impl Talk {
    pub fn send(&mut self, composed: u32, text: String) {
        let message = Message {
            images: self.in_box.kept().to_vec(),
            ..Message::plain(&text)
        };
        let jobs = self.in_box.jobs().ids();
        let own = jobs.filter(|job| !self.parked.0.iter().any(|w| w.jobs.contains(job)));
        let jobs: Vec<JobId> = own.collect();
        if message.is_blank() && jobs.is_empty() && self.draft.cited.is_empty() {
            return;
        }
        self.draft.sent(composed);
        self.note_written(&text);
        self.unsent_changed();
        if self.refusal_of_box().is_some() {
            self.note_back(&text);
            self.draft.put_last(text);
            return;
        }
        self.in_box.take();
        let citations = self.take_citations();
        self.parked.0.push(Waits {
            message,
            citations,
            jobs,
            is_refused: false,
        });
        self.send_parked();
    }

    pub fn send_parked(&mut self) {
        if self.copy.is_reading() {
            return;
        }
        while let Some(first) = self.parked.take_first() {
            let left = if first.is_refused {
                Some(first)
            } else {
                self.send_now(first)
            };
            if left.is_some() {
                self.return_parked(left);
            }
        }
    }

    pub(in crate::desk::talk) fn return_parked(&mut self, first: Option<Waits>) {
        let rest = std::mem::take(&mut self.parked.0);
        let (mut images, mut citations) = (Vec::new(), Vec::new());
        for waits in first.into_iter().chain(rest) {
            self.note_back(&waits.message.text);
            self.draft.put_last(waits.message.text);
            images.extend(waits.message.images);
            citations.extend(waits.citations);
        }
        self.in_box.give_back(images);
        self.draft.cited.give_back(citations);
        self.unsent_changed();
    }

    fn send_now(&mut self, waits: Waits) -> Option<Waits> {
        let goes_now = self.takes_message();
        if self.refuses_pictures(&waits.message.images) || !(goes_now || self.can_wait()) {
            return Some(waits);
        }
        if self.is_fork_box {
            let message = put_together(waits.citations, waits.message);
            self.tell(super::Told::Forks(message));
            return None;
        }
        if self.is_waiting() {
            self.start_with(put_together(waits.citations, waits.message));
            return None;
        }
        self.forget_go(goes_now, &waits.message.text);
        self.send_out(put_together(waits.citations, waits.message), goes_now);
        None
    }

    pub(in crate::desk::talk) fn can_wait(&self) -> bool {
        self.copy.is_shown() && self.thread.is_busy()
    }

    pub(in crate::desk::talk) fn send_out(&mut self, message: Message, goes_now: bool) -> Way {
        self.set_halted(false);
        self.release_agents();
        if goes_now {
            self.submit(message);
            return Way::Sent;
        }
        let way = match self.thread.mode_for(&message.text) {
            SendMode::Queue => {
                self.thread.queue_mut().push(message);
                self.tell(super::Told::Stirred);
                let is_held = self.thread.queue().is_held();
                Way::Queued { is_held }
            }
            SendMode::Steer => {
                self.steer(message);
                Way::Steered
            }
        };
        self.unsent_changed();
        way
    }
}

impl From<Asked> for SendMode {
    fn from(asked: Asked) -> Self {
        match asked {
            Asked::Queue => Self::Queue,
            Asked::Steer => Self::Steer,
        }
    }
}

impl From<SendMode> for Asked {
    fn from(mode: SendMode) -> Self {
        match mode {
            SendMode::Queue => Self::Queue,
            SendMode::Steer => Self::Steer,
        }
    }
}
