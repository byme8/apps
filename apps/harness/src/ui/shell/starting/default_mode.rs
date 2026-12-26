use std::collections::BTreeMap;

use gpui::{Context, Entity};

use crate::server::event::OptionValue;
use crate::store::record::Record;
use crate::thread::options::MODE;
use crate::ui::pane::Pane;
use crate::ui::shell::Shell;

struct Change<'a> {
    harness: &'a str,
    before: Option<OptionValue>,
    now: Option<OptionValue>,
}

impl Change<'_> {
    fn reaches(&self, record: &mut Record) -> bool {
        let is_present = record.harness == self.harness;
        let is_its = is_present || record.picks.contains_key(self.harness);
        let picked = record.picks.get(self.harness);
        let mode = picked.and_then(|picked| picked.get(MODE));
        if record.started || !is_its || mode != self.before.as_ref() {
            return false;
        }
        let picked = record.picks.entry(self.harness.to_string()).or_default();
        match &self.now {
            Some(mode) => picked.insert(MODE.to_string(), mode.clone()),
            None => picked.remove(MODE),
        };
        if is_present {
            record.session = None;
        }
        is_present
    }
}

impl Shell {
    pub(in crate::ui) fn default_modes(&self) -> &BTreeMap<String, String> {
        &self.store.saved().default_modes
    }

    pub(in crate::ui) fn set_default_mode(
        &mut self,
        harness: &str,
        mode: Option<String>,
        cx: &mut Context<Self>,
    ) {
        let before = self.default_modes().get(harness).cloned();
        if before == mode {
            return;
        }
        let change = Change {
            harness,
            before: before.map(OptionValue::Choice),
            now: mode.clone().map(OptionValue::Choice),
        };
        let followed = self.store.change(cx, |saved| {
            match mode {
                Some(mode) => saved.default_modes.insert(harness.to_string(), mode),
                None => saved.default_modes.remove(harness),
            };
            let mut followed = Vec::new();
            for record in &mut saved.threads {
                if change.reaches(record) {
                    followed.push((record.id, record.picked()));
                }
            }
            followed
        });
        for pane in self.panes.values() {
            if pane.read(cx).thread().harness() == harness {
                self.tell_modes(pane, cx);
            }
        }
        for (thread, picked) in followed {
            if let Some(pane) = self.panes.get(&thread) {
                pane.update(cx, |pane, cx| pane.start_over(picked, cx));
            }
        }
        cx.notify();
    }

    pub(in crate::ui::shell) fn tell_modes(&self, pane: &Entity<Pane>, cx: &mut Context<Self>) {
        let Some(record) = self.store.thread(pane.read(cx).thread().id) else {
            return;
        };
        let default = self.default_modes().get(&record.harness).cloned();
        let is_from_agent = record.creator.is_some();
        pane.update(cx, |pane, _| pane.mind_modes(default, is_from_agent));
    }
}
