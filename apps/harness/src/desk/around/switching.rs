use super::carrying::chosen;
use crate::desk::Desk;
use crate::desk::talk::Talk;
use crate::harness::Harness;
use crate::server::event::OptionValue;
use crate::store::record::Record;
use crate::thread::ThreadId;
use crate::thread::options::{MODE, MODEL};

#[derive(Clone)]
pub struct Switch {
    pub thread: ThreadId,
    pub agent: String,
    pub model: Option<String>,
    pub keeps_free: bool,
}

impl Switch {
    pub fn new(thread: ThreadId, agent: &str, model: Option<String>) -> Self {
        Self {
            thread,
            agent: agent.to_string(),
            model,
            keeps_free: false,
        }
    }
}

impl Desk {
    pub(super) fn switchable(&self, switch: &Switch) -> Option<&Harness> {
        let mut ready = self.harnesses.iter().filter(|harness| harness.is_ready());
        let harness = ready.find(|ready| ready.id == switch.agent)?;
        let record = self.store.thread(switch.thread)?;
        let talk = self.talks.get(&switch.thread)?;
        let is_other = record.harness != switch.agent;
        let may_lead = !record.is_main || harness.harness_tools;
        (is_other && may_lead && talk.thread.can_switch()).then_some(harness)
    }

    pub(in crate::desk) fn hand_over(&mut self, switch: &Switch) {
        let Some(harness) = self.switchable(switch).cloned() else {
            return;
        };
        let (thread, agent) = (switch.thread, &switch.agent);
        let carried = self.carried(switch, &harness);
        self.with_thread(thread, Talk::leave);
        self.hear_touched();
        let Some(talk) = self.talks.get(&thread) else {
            return;
        };
        let session = talk.thread.session_of(agent).map(str::to_string);
        let mode = match &carried {
            Some(carried) => carried.mode.as_ref().map(chosen),
            None => self.default_mode_of(agent),
        };
        let lost = carried.as_ref().filter(|carried| carried.mode.is_none());
        let due = lost.map(|carried| carried.level);
        self.store.edit(thread, |record| {
            record.harness.clone_from(agent);
            record.session = session;
            record.mode_due = due;
            let picked = record.picked_mut();
            if let Some(model) = switch.model.clone() {
                picked.insert(MODEL.to_string(), OptionValue::Choice(model));
            }
            match mode {
                Some(mode) => picked.insert(MODE.to_string(), mode),
                None => picked.remove(MODE),
            };
        });
        let picked = self.store.thread(thread).map(Record::picked);
        self.with_thread(thread, |talk| {
            talk.turn_to(harness, picked.unwrap_or_default());
            talk.thread.owe_mode(due);
            if let Some(carried) = carried.filter(|carried| !carried.is_equal) {
                talk.thread
                    .note_carried(&carried.gone, carried.mode.as_ref());
            }
        });
        self.equip(thread);
        self.list_is_old();
    }
}
