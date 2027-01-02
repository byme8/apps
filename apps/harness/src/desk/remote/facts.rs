use std::collections::{BTreeMap, HashMap, HashSet};
use std::iter::successors;
use std::time::Duration;

use harness_remote::wire::{AgentName, Fact, FolderName, FromHost, GroupName, List, Mark};

use crate::desk::Desk;
use crate::desk::timers::Purpose;
use crate::list::model::{self, folder_choices, title_of};
use crate::list::row::unavailable;
use crate::list::tree::groups_of;
use crate::store::now;
use crate::thread::ThreadId;

const BETWEEN_TELLS: Duration = Duration::from_millis(100);

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Picture {
    facts: BTreeMap<u64, Fact>,
    groups: Vec<GroupName>,
    folders: Vec<FolderName>,
    agents: Vec<AgentName>,
}

#[derive(Default)]
pub struct Told {
    picture: Picture,
    made: u32,
}

fn mark(mark: model::Mark) -> Mark {
    match mark {
        model::Mark::None => Mark::None,
        model::Mark::Finished => Mark::Finished,
        model::Mark::Working => Mark::Working,
        model::Mark::Held => Mark::Held,
        model::Mark::Failed => Mark::Failed,
        model::Mark::Asking => Mark::Asking,
        model::Mark::Waiting => Mark::Waiting,
    }
}

pub fn empty() -> FromHost {
    FromHost::List(Picture::default().whole())
}

impl Picture {
    fn whole(&self) -> List {
        List {
            now: now(),
            whole: true,
            facts: self.facts.values().cloned().collect(),
            gone: Vec::new(),
            groups: Some(self.groups.clone()),
            folders: Some(self.folders.clone()),
            agents: Some(self.agents.clone()),
        }
    }

    fn since(&self, before: &Self) -> Option<List> {
        if self == before {
            return None;
        }
        let changed = self.facts.iter();
        let changed = changed.filter(|(thread, fact)| before.facts.get(thread) != Some(fact));
        let gone = before.facts.keys();
        let gone = gone.filter(|thread| !self.facts.contains_key(thread));
        Some(List {
            now: now(),
            whole: false,
            facts: changed.map(|(_, fact)| fact.clone()).collect(),
            gone: gone.copied().collect(),
            groups: (self.groups != before.groups).then(|| self.groups.clone()),
            folders: (self.folders != before.folders).then(|| self.folders.clone()),
            agents: (self.agents != before.agents).then(|| self.agents.clone()),
        })
    }
}

impl Desk {
    fn picture(&self) -> Picture {
        let saved = self.store.saved();
        let groups = groups_of(saved);
        let listed = || saved.threads.iter().filter(|record| record.is_listed());
        let sent: HashSet<ThreadId> = listed().map(|record| record.id).collect();
        let parents = saved.threads.iter();
        let parents = parents.filter_map(|record| Some((record.id, record.parent?)));
        let parents: HashMap<ThreadId, ThreadId> = parents.collect();
        let parent_of = |thread: &ThreadId| parents.get(thread).copied();
        let facts = listed().map(|record| {
            let seen = if record.unseen {
                model::Mark::Finished
            } else {
                model::Mark::None
            };
            let mut above = successors(record.parent, parent_of);
            let parent = above.find(|above| sent.contains(above));
            let fact = Fact {
                thread: record.id.0,
                title: title_of(record).to_string(),
                agent: record.harness.clone(),
                folder: record.folder.display().to_string(),
                repository: None,
                group: groups.get(&record.id).map(|group| group.0),
                parent: parent.map(|parent| parent.0),
                mark: mark(self.mark(record.id).max(seen)),
                unavailable: self.is_unknown(record).then(|| unavailable(record)),
                used: record.used,
                by_person: record.creator.is_none(),
            };
            (record.id.0, fact)
        });
        let named = saved.groups.iter().map(|group| GroupName {
            id: group.id.0,
            name: group.name.clone(),
        });
        let folders = folder_choices(saved).into_iter().map(|choice| FolderName {
            path: choice.path.display().to_string(),
            name: choice.name.to_string(),
        });
        let agents = self.harnesses.iter().map(|harness| AgentName {
            id: harness.id.clone(),
            name: harness.name.clone(),
        });
        Picture {
            facts: facts.collect(),
            groups: named.collect(),
            folders: folders.collect(),
            agents: agents.collect(),
        }
    }

    pub(in crate::desk) fn follow_facts(&mut self) {
        let is_old = self.remote.told.made != self.listing.made;
        if is_old && !self.remote.guests.watching().is_empty() {
            self.timers.set_once(Purpose::Facts, BETWEEN_TELLS);
        }
    }

    pub(in crate::desk) fn tell_facts(&mut self) {
        let now = self.picture();
        let told = &mut self.remote.told;
        told.made = self.listing.made;
        let change = now.since(&told.picture);
        told.picture = now;
        let Some(change) = change.map(FromHost::List) else {
            return;
        };
        for (link, key) in self.remote.guests.watching() {
            if self.remote.sees_ours(&key) {
                self.send_to(link, &change);
            }
        }
    }

    pub(super) fn whole_list(&mut self) -> FromHost {
        self.tell_facts();
        FromHost::List(self.remote.told.picture.whole())
    }
}
