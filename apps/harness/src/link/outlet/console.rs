use super::only::Only;
use crate::link::beside::console::{ConsoleChange, ConsoleState, KindForm, LogEntry, ScenarioRow};

#[derive(Default)]
pub struct Console {
    pub kinds: Vec<KindForm>,
    pub scenarios: Vec<ScenarioRow>,
    pub state: ConsoleState,
    pub log: Vec<LogEntry>,
    pub used: Vec<(u32, Option<String>)>,
}

#[derive(Default)]
pub struct Sent {
    kinds: Only<Vec<KindForm>>,
    scenarios: Only<Vec<ScenarioRow>>,
    state: Only<ConsoleState>,
    thread: Only<Option<u64>>,
    last: u32,
}

impl Sent {
    pub fn changes(&mut self, now: &Console) -> Vec<ConsoleChange> {
        let kinds = self.kinds.changed(&now.kinds);
        let scenarios = self.scenarios.changed(&now.scenarios);
        let state = self.state.changed(&now.state);
        let mut changes: Vec<ConsoleChange> = [
            kinds.map(|kinds| ConsoleChange::Kinds { kinds }),
            scenarios.map(|list| ConsoleChange::Scenarios { list }),
            state.map(|state| ConsoleChange::State {
                state: Box::new(state),
            }),
        ]
        .into_iter()
        .flatten()
        .collect();
        changes.extend(self.logged(now));
        let used = now.used.iter().cloned();
        changes.extend(used.map(|(form, problem)| ConsoleChange::Used { form, problem }));
        changes
    }

    fn logged(&mut self, now: &Console) -> Option<ConsoleChange> {
        let thread = self.thread.changed(&now.state.thread);
        let last = std::mem::replace(&mut self.last, now.log.last().map_or(0, |one| one.number));
        if let Some(thread) = thread {
            let entries = now.log.clone();
            return Some(ConsoleChange::Log { thread, entries });
        }
        let new = now.log.iter().filter(|one| one.number > last);
        let entries: Vec<LogEntry> = new.cloned().collect();
        (!entries.is_empty()).then_some(ConsoleChange::Logged { entries })
    }
}
