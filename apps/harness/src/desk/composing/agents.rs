use std::path::Path;

use crate::desk::around::switching::Switch;
use crate::desk::talk::choosing::Outfit;
use crate::desk::{Desk, WindowName};
use crate::link::compose::message_box::SendMode;
use crate::store::record::Record;
use crate::thread::ThreadId;

impl Desk {
    pub(in crate::desk) fn outfit_of(&self, record: &Record) -> Outfit {
        let send_mode = self.store.saved().send_mode.get(&record.harness);
        let others = self.harnesses.iter();
        let others = others.filter(|other| other.id != record.harness && other.is_ready());
        let others = others.filter(|other| !record.is_main || other.harness_tools);
        let is_fork = self.forks.record(record.id).is_some();
        let others = others.filter(|_| !is_fork);
        Outfit {
            send_mode: send_mode.copied().unwrap_or_default(),
            others: others.cloned().collect(),
        }
    }

    pub(super) fn pick_send_mode(&mut self, thread: ThreadId, mode: SendMode) {
        let Some(harness) = self.store.thread(thread).map(|r| r.harness.clone()) else {
            return;
        };
        let mode = mode.into();
        let threads = self.store.saved().threads.iter();
        let same = threads.filter(|record| record.harness == harness);
        let same: Vec<ThreadId> = same.map(|record| record.id).collect();
        for thread in same {
            self.with_thread(thread, |talk| talk.thread.set_send_mode(mode));
        }
        self.store
            .change(|saved| saved.send_mode.insert(harness, mode));
    }

    pub(super) fn pick_agent(&mut self, name: WindowName, switch: Switch) {
        self.ask_or_hand_over(name, switch);
    }

    pub(super) fn move_draft(&mut self, name: WindowName, draft: ThreadId, folder: Option<String>) {
        match folder {
            Some(folder) => self.move_draft_to(draft, Path::new(&folder)),
            None => self.choose_folder_of(name, draft),
        }
    }
}
