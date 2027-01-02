use std::cmp::Reverse;
use std::path::Path;
use std::time::{Duration, Instant};

use crate::desk::Desk;
use crate::desk::timers::Purpose;
use crate::link::around::details::{
    Details, NotesOf, PinKind, PinnedItem, RunState, StartedBy, SubAgent, Usage,
};
use crate::list::model::title_of;
use crate::store::record::Record;
use crate::thread::pins::{Pins, What};
use crate::thread::sub_agents::{self, SubAgentState};
use crate::thread::{Thread, ThreadId};

const BETWEEN: Duration = Duration::from_millis(250);

pub struct Shown {
    thread: ThreadId,
    at: Instant,
    pub details: Details,
}

pub fn home_shortened(folder: &Path, home: Option<&Path>) -> String {
    match home.and_then(|home| folder.strip_prefix(home).ok()) {
        Some(rest) if rest.as_os_str().is_empty() => "~".to_string(),
        Some(rest) => Path::new("~").join(rest).display().to_string(),
        None => folder.display().to_string(),
    }
}

fn state(state: SubAgentState) -> RunState {
    match state {
        SubAgentState::Working => RunState::Working,
        SubAgentState::Done => RunState::Done,
        SubAgentState::Failed => RunState::Failed,
        SubAgentState::Stopped => RunState::Stopped,
    }
}

fn sub_agent(agent: &sub_agents::SubAgent) -> SubAgent {
    SubAgent {
        id: agent.id.clone(),
        name: agent.name.clone(),
        about: agent.kind.clone(),
        state: state(agent.state),
        started: agent.started,
        ended: agent.ended,
        context: agent.context,
        doing: agent.doing.clone(),
    }
}

pub fn in_order(agents: &[sub_agents::SubAgent]) -> Vec<SubAgent> {
    let working = agents.iter().filter(|agent| agent.is_working());
    let ended = agents.iter().filter(|agent| !agent.is_working());
    let mut ended: Vec<_> = ended.collect();
    ended.sort_by_key(|agent| Reverse(agent.ended));
    working.chain(ended).map(sub_agent).collect()
}

fn pinned_items(pins: &Pins) -> Vec<PinnedItem> {
    let items = pins.by_name().into_iter().map(|pin| PinnedItem {
        kind: match pin.what {
            What::Page { .. } => PinKind::Page,
            What::Note { .. } => PinKind::Note,
        },
        name: pin.name.clone(),
        updated: pin.updated,
        entry: pin.entry(),
    });
    items.collect()
}

impl Desk {
    fn started_by(&self, record: &Record) -> Option<StartedBy> {
        let creator = record.creator.as_ref()?;
        let present = self.store.thread(creator.thread);
        Some(StartedBy {
            thread: present.map(|record| record.id.0),
            title: present.map_or_else(
                || creator.title.clone(),
                |record| title_of(record).to_string(),
            ),
        })
    }

    fn details_of(&self, thread: ThreadId) -> Option<Details> {
        let record = self.store.thread(thread)?;
        let saved = self.store.saved();
        let group = saved.group_of(thread);
        let talk = self.talks.get(&thread).map(|talk| &talk.thread);
        let usage = talk.and_then(Thread::usage);
        Some(Details {
            agent: record.harness.clone(),
            path: home_shortened(&record.folder, std::env::home_dir().as_deref()),
            started_by: self.started_by(record),
            notes: group.map(|group| NotesOf {
                group: group.id.0,
                name: group.name.clone(),
                has_notes: !group.notes.is_empty(),
            }),
            is_settled: record.is_settled(),
            has_symbols: talk
                .and_then(Thread::has_symbols)
                .unwrap_or_else(|| saved.symbols_from(&record.folder).is_some()),
            pins: self.pins_of(thread).map_or_else(Vec::new, pinned_items),
            repo: self.around.repositories.shown_at(&record.folder),
            usage: usage.map(|usage| Usage {
                used: usage.used,
                size: usage.size,
                compacts_at: usage.compacts_at,
            }),
            sub_agents: talk.map_or_else(Vec::new, |thread| in_order(thread.sub_agents())),
            background: self.background.shown(thread),
        })
    }

    pub(super) fn follow_details(&mut self) {
        self.timers.clear(Purpose::Details);
        for at in 0..self.windows.len() {
            let thread = self.windows[at].thread();
            let details = thread.and_then(|thread| self.details_of(thread));
            let shown = &mut self.windows[at].around.shown;
            let (Some(thread), Some(details)) = (thread, details) else {
                *shown = None;
                continue;
            };
            if let Some(shown) = shown.as_ref().filter(|shown| shown.thread == thread) {
                let passed = shown.at.elapsed();
                if shown.details == details {
                    continue;
                }
                if passed < BETWEEN {
                    self.timers.set_once(Purpose::Details, BETWEEN - passed);
                    continue;
                }
            }
            *shown = Some(Shown {
                thread,
                at: Instant::now(),
                details,
            });
        }
    }
}
