use crate::desk::Desk;
use crate::server::event::OptionValue;
use crate::store::record::Record;
use crate::thread::ThreadId;
use crate::thread::options::MODE;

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

impl Desk {
    pub(super) fn set_default_mode(&mut self, harness: &str, mode: Option<String>) {
        let before = self.store.saved().default_modes.get(harness).cloned();
        if before == mode {
            return;
        }
        let change = Change {
            harness,
            before: before.map(OptionValue::Choice),
            now: mode.clone().map(OptionValue::Choice),
        };
        let followed = self.store.change(|saved| {
            match &mode {
                Some(mode) => saved
                    .default_modes
                    .insert(harness.to_string(), mode.clone()),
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
        self.tell_modes(harness, mode.as_ref());
        for (thread, picked) in followed {
            self.with_thread(thread, |talk| talk.start_over(picked));
        }
    }

    fn tell_modes(&mut self, harness: &str, default: Option<&String>) {
        let own = self.talks.iter();
        let own = own.filter(|(_, talk)| talk.thread.harness() == harness);
        let own: Vec<ThreadId> = own.map(|(thread, _)| *thread).collect();
        for thread in own {
            let record = self.store.thread(thread);
            let is_from_agent = record.is_some_and(|record| record.creator.is_some());
            self.with_thread(thread, |talk| {
                talk.mind_modes(default.cloned(), is_from_agent);
            });
        }
    }
}
