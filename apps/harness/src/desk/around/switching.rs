use crate::desk::Desk;
use crate::desk::talk::Talk;
use crate::server::event::OptionValue;
use crate::store::record::Record;
use crate::thread::ThreadId;
use crate::thread::options::MODEL;

impl Desk {
    pub(in crate::desk) fn hand_over(
        &mut self,
        thread: ThreadId,
        agent: &str,
        model: Option<String>,
    ) {
        let mut ready = self.harnesses.iter().filter(|harness| harness.is_ready());
        let Some(harness) = ready.find(|ready| ready.id == agent).cloned() else {
            return;
        };
        let record = self.store.thread(thread);
        let is_own = record.is_none_or(|record| record.harness == agent);
        let talk = self.talks.get(&thread);
        if is_own || !talk.is_some_and(|talk| talk.thread.can_switch()) {
            return;
        }
        self.with_thread(thread, Talk::leave);
        self.hear_touched();
        let Some(talk) = self.talks.get(&thread) else {
            return;
        };
        let session = talk.thread.session_of(agent).map(str::to_string);
        let default = self.store.saved().default_modes.get(agent).cloned();
        self.store.edit(thread, |record| {
            record.harness = agent.to_string();
            record.session = session;
            if let Some(model) = model {
                let model = OptionValue::Choice(model);
                record.picked_mut().insert(MODEL.to_string(), model);
            }
            if !record.started {
                record.begin_in(default.as_deref());
            }
        });
        let picked = self.store.thread(thread).map(Record::picked);
        self.with_thread(thread, |talk| {
            talk.turn_to(harness, picked.unwrap_or_default());
        });
        self.equip(thread);
        self.list_is_old();
    }
}
