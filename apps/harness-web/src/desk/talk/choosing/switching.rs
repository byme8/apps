use super::Other;
use crate::desk::talk::Talk;
use crate::harness::Harness;
use crate::thread::opening::Picked;

impl Talk {
    pub fn turn_to(&mut self, harness: Harness, picked: Picked) {
        let offer = self.offer_of(&harness.id).cloned();
        let others = &mut self.offers.others;
        others.retain(|other| other.harness.id != harness.id);
        if let Some(left) = self.harness.take() {
            let offer = Some(self.thread.offer().clone());
            others.push(Other {
                harness: left,
                offer: offer.filter(|offer| !offer.options.is_empty()),
            });
        }
        self.copy.leave_out_offer();
        self.kept_offer = None;
        self.asked = false;
        self.forget_by_hand();
        self.thread
            .turn_to(&harness.id, picked, offer.unwrap_or_default());
        self.read_offer_of(&harness.id);
        self.set_harness(Some(harness));
    }

    pub(super) fn blocked(&self) -> Option<String> {
        let agent = self.thread.agent();
        let is_blocked = !self.offers.others.is_empty() && !self.thread.can_switch();
        is_blocked.then(|| format!("Can be picked when {agent} has finished."))
    }
}
