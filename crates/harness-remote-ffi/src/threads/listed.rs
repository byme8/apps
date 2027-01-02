use std::collections::BTreeMap;

use harness_remote::wire::{AgentName, Fact, FolderName, GroupName, List};

const SMALLEST_SHIFT_MS: u64 = 2_000;

#[derive(Debug, Default)]
pub struct Listed {
    pub(super) facts: BTreeMap<u64, Fact>,
    pub(super) groups: Vec<GroupName>,
    pub(super) folders: Vec<FolderName>,
    pub(super) agents: Vec<AgentName>,
    ahead: i64,
}

impl Listed {
    pub fn hear(&mut self, list: List, now: u64) {
        let ahead = now.cast_signed().saturating_sub(list.now.cast_signed());
        let is_later = ahead > self.ahead;
        let is_new = ahead.abs_diff(self.ahead) > SMALLEST_SHIFT_MS;
        if is_new && (list.whole || !is_later) {
            self.ahead = ahead;
        }
        if list.whole {
            self.facts.clear();
        }
        for thread in &list.gone {
            self.facts.remove(thread);
        }
        let facts = list.facts.into_iter().map(|fact| (fact.thread, fact));
        self.facts.extend(facts);
        if let Some(groups) = list.groups {
            self.groups = groups;
        }
        if let Some(folders) = list.folders {
            self.folders = folders;
        }
        if let Some(agents) = list.agents {
            self.agents = agents;
        }
    }

    pub(super) fn in_our_clock(&self, used: u64) -> u64 {
        if used == 0 {
            return 0;
        }
        used.saturating_add_signed(self.ahead)
    }
}
