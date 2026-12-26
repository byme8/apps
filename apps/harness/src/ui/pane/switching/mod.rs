use std::sync::Arc;

use gpui::Context;

use super::Pane;
use super::model_picker::agents::Other;
use crate::harness::Harness;
use crate::harness::names::Names;
use crate::thread::message::ImageFile;
use crate::thread::opening::Picked;

impl Pane {
    pub fn know(&mut self, names: Arc<Names>, cx: &mut Context<Self>) {
        self.thread.know(names);
        self.show_queue(cx);
        cx.notify();
    }

    #[cfg(test)]
    pub fn blocked_reason(&self) -> Option<String> {
        let others = &self.options.others;
        let agents =
            super::model_picker::agents::Agents::of(&self.thread, self.harness.as_ref(), others);
        agents.blocked().map(str::to_string)
    }

    pub fn leave(&mut self, cx: &mut Context<Self>) {
        self.save(cx);
        self.close(cx);
        self.save(cx);
    }

    pub fn turn_to(&mut self, harness: Harness, picked: Picked, cx: &mut Context<Self>) {
        let others = &mut self.options.others;
        let at = others
            .iter()
            .position(|other| other.harness.id == harness.id);
        let offer = at.and_then(|at| others.remove(at).offer);
        if let Some(left) = self.harness.take() {
            let offer = Some(self.thread.offer().clone());
            others.push(Other {
                harness: left,
                offer: offer.filter(|offer| !offer.options.is_empty()),
            });
        }
        let offer = offer.unwrap_or_default();
        self.thread.turn_to(&harness.id, picked, offer);
        self.harness = Some(harness);
        self.options.kept = None;
        self.asked = false;
        self.by_hand = None;
        self.read_offer(cx);
        cx.notify();
    }

    pub fn set_others(&mut self, harnesses: Vec<Harness>, cx: &mut Context<Self>) {
        let mut before = std::mem::take(&mut self.options.others);
        let others = harnesses.into_iter().map(|harness| {
            let known = before
                .iter_mut()
                .find(|other| other.harness.id == harness.id);
            let offer = known.and_then(|other| other.offer.take());
            Other { harness, offer }
        });
        self.options.others = others.collect();
        self.read_other_offers(cx);
        cx.notify();
    }

    pub fn read_offers(&mut self, cx: &mut Context<Self>) {
        self.read_offer(cx);
        self.read_other_offers(cx);
    }

    fn read_other_offers(&self, cx: &mut Context<Self>) {
        for other in &self.options.others {
            let id = other.harness.id.clone();
            let conversations = self.copy.conversations();
            let reading = conversations.read_offer(&id, &self.folder);
            cx.spawn(async move |pane, cx| {
                let Ok(Some(offer)) = reading.recv_async().await else {
                    return;
                };
                let _ = pane.update(cx, |pane, cx| {
                    let mut others = pane.options.others.iter_mut();
                    if let Some(other) = others.find(|other| other.harness.id == id) {
                        other.offer = Some(offer);
                        cx.notify();
                    }
                });
            })
            .detach();
        }
    }

    pub(super) fn refuses_pictures(&self, images: &[ImageFile]) -> bool {
        let harness = self.harness.as_ref();
        !images.is_empty() && harness.is_some_and(|harness| !harness.images)
    }

    fn refusal(&self, images: &[ImageFile], remedy: &str) -> Option<String> {
        let is_refused = self.refuses_pictures(images);
        let agent = self.thread.agent();
        is_refused
            .then(|| format!("{agent} does not take images. {remedy}, or pick another agent."))
    }

    pub(super) fn refusal_of_box(&self) -> Option<String> {
        self.refusal(&self.composer.pictures(), "Remove them")
    }

    pub(super) fn refusal_of_queue(&self) -> Option<String> {
        let next = self.thread.queue().messages().next()?;
        self.refusal(&next.images, "Remove the message")
    }
}
