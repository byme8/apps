use gpui::Context;

use super::Shell;
use crate::harness::Harness;
use crate::thread::ThreadId;
use crate::thread::opening::Picked;

impl Shell {
    pub(super) fn switch(
        &mut self,
        thread: ThreadId,
        harness: &str,
        picked: &Picked,
        cx: &mut Context<Self>,
    ) {
        let mut ready = self.harnesses.iter().filter(|harness| harness.is_ready());
        let Some(harness) = ready.find(|ready| ready.id == harness).cloned() else {
            return;
        };
        let Some(pane) = self.panes.get(&thread).cloned() else {
            return;
        };
        if !pane.read(cx).thread().can_switch() {
            return;
        }
        pane.update(cx, |pane, cx| pane.leave(cx));
        let session = pane.read(cx).thread().session_of(&harness.id);
        let session = session.map(str::to_string);
        let default = self.default_modes().get(&harness.id).cloned();
        self.store.edit(cx, thread, |record| {
            record.harness.clone_from(&harness.id);
            record.session = session;
            if !picked.is_empty() {
                record.picked_mut().extend(picked.clone());
            }
            if !record.started {
                record.begin_in(default.as_deref());
            }
        });
        let Some(record) = self.store.thread(thread) else {
            return;
        };
        let picked = record.picked();
        pane.update(cx, |pane, cx| pane.turn_to(harness, picked, cx));
        self.equip(&pane, cx);
        self.refresh(cx);
    }

    pub(super) fn others_than(&self, own: &str) -> Vec<Harness> {
        let harnesses = self.harnesses.iter();
        let others = harnesses.filter(|harness| harness.id != own && harness.is_ready());
        others.cloned().collect()
    }

    pub fn agent_of(&self, thread: ThreadId) -> Option<&str> {
        let own = &self.store.thread(thread)?.harness;
        let harness = self.harnesses.iter().find(|harness| harness.id == *own);
        harness.map(|harness| harness.name.as_str())
    }
}
