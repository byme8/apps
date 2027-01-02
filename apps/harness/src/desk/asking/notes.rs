use std::time::Duration;

use crate::desk::Desk;
use crate::desk::timers::Purpose;
use crate::link::threads::Note;

const UNSAID: Duration = Duration::from_secs(1);
const CRASHED: &str = "The window failed three times or stopped answering, so no thread is open. A page in the last thread may be the cause.";

#[derive(Default)]
pub struct Said {
    hidden: Option<String>,
    pub has_crashed: bool,
}

impl Desk {
    fn stored(&self) -> Option<String> {
        self.store.failure().or_else(|| {
            let doing = self.store.doing().filter(|(_, elapsed)| *elapsed >= UNSAID);
            let doing = doing.map(|(doing, _)| doing.said().to_string());
            let told: Vec<String> = doing.into_iter().chain(self.store.notices()).collect();
            (!told.is_empty()).then(|| told.join(" "))
        })
    }

    pub(in crate::desk) fn note(&self) -> Option<Note> {
        let hidden = self.said.hidden.as_ref();
        let stored = self.stored().filter(|stored| Some(stored) != hidden);
        let is_failure =
            self.said.has_crashed || stored.is_some() && self.store.failure().is_some();
        let crashed = self.said.has_crashed.then(|| CRASHED.to_string());
        let failed = self.terminal_problem().into_iter();
        let failed: Vec<String> = failed.chain(self.forks.problem.clone()).collect();
        let is_failure = is_failure || !failed.is_empty();
        let told: Vec<String> = failed.into_iter().chain(crashed).chain(stored).collect();
        (!told.is_empty()).then(|| Note {
            text: told.join(" "),
            is_failure,
            can_hide: true,
        })
    }

    pub(in crate::desk) fn hide_note(&mut self) {
        self.said.has_crashed = false;
        self.forks.problem = None;
        self.hide_terminal_problem();
        if let Some(stored) = self.stored() {
            self.said.hidden = Some(stored);
        }
    }

    pub(in crate::desk) fn troubled(&mut self) {
        if let Some((_, elapsed)) = self.store.doing() {
            self.timers
                .set(Purpose::NoteDoing, UNSAID.saturating_sub(elapsed));
        }
    }
}
