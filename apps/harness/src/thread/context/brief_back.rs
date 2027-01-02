use std::sync::Arc;

use super::apparatus::{Brief, NUMBER};
use crate::thread::Thread;
use crate::thread::steering::InFlight;
use crate::thread::transcript::Speaker;

impl Thread {
    pub(in crate::thread) fn brief_unread(&mut self, brief: Option<&Brief>) {
        let Some(brief) = brief.filter(|brief| !brief.entries.is_empty()) else {
            return;
        };
        let told = Arc::make_mut(&mut self.briefed.told);
        if brief.has_instructions {
            told.instructions = 0;
        }
        for (thread, task) in &brief.tasks {
            if let Some(known) = told.tasks.get_mut(thread).filter(|known| *known == task) {
                known.told.clear();
            }
        }
    }

    pub(in crate::thread) fn withdraw_brief(&mut self, brief: Option<&Brief>) {
        self.brief_unread(brief);
        for entry in brief.into_iter().flat_map(|brief| &brief.entries) {
            self.transcript.withdraw_note(*entry);
        }
    }

    pub(in crate::thread) fn take_back_briefs(&mut self, returned: &[InFlight]) {
        for sent in returned {
            self.withdraw_brief(sent.brief.as_ref());
        }
    }

    pub(in crate::thread) fn keep_taken_back(&mut self, uuid: &str, brief: Option<Brief>) {
        if let Some(mut brief) = brief {
            brief.entries.clear();
            self.briefed.taken_back.push((uuid.to_string(), brief));
        }
    }

    pub(in crate::thread) fn settle_taken_back(&mut self, read: &[String]) {
        let mut known = std::mem::take(&mut self.briefed.taken_back);
        known.retain(|(uuid, _)| read.contains(uuid));
        if known.is_empty() {
            return;
        }
        for line in known.iter().flat_map(|(_, brief)| &brief.lines) {
            self.transcript.remark(Speaker::Notes, line.clone());
        }
        let told = Arc::make_mut(&mut self.briefed.told);
        for (_, brief) in known.iter().rev() {
            if brief.has_instructions {
                told.instructions = NUMBER;
            }
            for (thread, task) in &brief.tasks {
                let cleared = told.tasks.get_mut(thread);
                if let Some(cleared) = cleared.filter(|known| known.told.is_empty()) {
                    *cleared = task.clone();
                }
            }
        }
    }
}
