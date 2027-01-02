use std::path::{Path, PathBuf};

use super::StartAt;
use crate::desk::{Desk, WindowName};
use crate::harness::Harness;
use crate::store::record::Record;
use crate::thread::ThreadId;

const TO_BE_CHOSEN: &str = "";

fn is_undecided(record: &Record) -> bool {
    record.harness == TO_BE_CHOSEN
}

impl Desk {
    fn current_folder(&self, name: WindowName) -> Option<PathBuf> {
        let record = self.store.thread(self.open_in(name)?)?;
        (!record.is_main).then(|| record.folder.clone())
    }

    pub(in crate::desk) fn new_thread(&mut self, name: WindowName, folder: Option<PathBuf>) {
        if self.is_asking(name) || !self.store.is_listed() {
            return;
        }
        let latest = || {
            let known = self.store.saved().known_folders();
            known.first().map(|folder| folder.to_path_buf())
        };
        let folder = folder.or_else(|| self.current_folder(name)).or_else(latest);
        match folder {
            Some(folder) => self.start_at(name, &StartAt::in_folder(folder)),
            None => self.choose_folder(name),
        }
    }

    pub(super) fn new_draft_to_choose(&mut self, folder: &Path) -> ThreadId {
        let draft = self.new_draft(TO_BE_CHOSEN, folder);
        self.show_folder(folder);
        draft
    }

    fn new_draft(&mut self, harness: &str, folder: &Path) -> ThreadId {
        let last = self.store.saved().last_harness.clone();
        let draft = self.store.new_thread(harness, folder);
        if harness == TO_BE_CHOSEN {
            self.store.change(|saved| saved.last_harness = last);
        }
        draft
    }

    pub(in crate::desk) fn start_at(&mut self, name: WindowName, at: &StartAt) {
        let folder = at.folder.as_path();
        let is_fitting = |id: &ThreadId| {
            let record = self.store.thread(*id);
            record.is_some_and(|record| record.folder == folder)
        };
        if let Some(blank) = self.blank_in(name).filter(is_fitting) {
            self.put_draft(blank, &at.place);
        } else {
            let draft = self.new_draft(&self.agent_to_start(), folder);
            self.put_draft(draft, &at.place);
            self.open(name, draft);
        }
    }

    fn agent_to_start(&self) -> String {
        let last = self.store.saved().last_harness.as_ref();
        let ready = self.harnesses.iter().filter(|harness| harness.is_ready());
        let mut offered = ready.chain(&self.harnesses);
        let chosen = offered
            .clone()
            .find(|harness| harness.is_ready() && Some(&harness.id) == last)
            .or_else(|| offered.next());
        chosen.map_or_else(|| TO_BE_CHOSEN.to_string(), |harness| harness.id.clone())
    }

    pub(in crate::desk) fn choose_harnesses(&mut self) {
        if !self.store.saved().threads.iter().any(is_undecided) {
            return;
        }
        let last = self.store.saved().last_harness.as_ref();
        let mut offered = self.harnesses.iter();
        let chosen = offered
            .clone()
            .find(|harness| Some(&harness.id) == last)
            .or_else(|| offered.find(|harness| harness.is_ready()))
            .or(self.harnesses.first());
        let Some(chosen) = chosen.map(|harness: &Harness| harness.id.clone()) else {
            return;
        };
        let decided = self.store.change(|saved| {
            let default = saved.default_modes.get(&chosen).map(String::as_str);
            let mut decided = Vec::new();
            for record in saved.threads.iter_mut().filter(|r| is_undecided(r)) {
                record.harness.clone_from(&chosen);
                record.begin_in(default);
                decided.push((record.id, record.picked()));
            }
            saved.last_harness = Some(chosen);
            decided
        });
        for (thread, picked) in decided {
            self.with_thread(thread, |talk| talk.want(picked));
        }
    }
}
