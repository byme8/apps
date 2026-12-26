use std::time::Duration;

use gpui::{App, Entity};

use super::Shell;
use crate::server::ServerState;
use crate::store::database::Conversations;
use crate::thread::ThreadId;
use crate::thread::state::State;
use crate::ui::pane::Pane;

const LONGEST: Duration = Duration::from_secs(5);

impl Shell {
    pub fn settled(&self, cx: &App) -> bool {
        let state = |pane: &Entity<Pane>| pane.read(cx).thread().state().clone();
        let rests = |pane: &Entity<Pane>| {
            let is_reading = pane.read(cx).is_reading();
            !is_reading && !matches!(state(pane), State::Loading | State::Working)
        };
        let has_failed = self
            .active_pane()
            .is_some_and(|pane| matches!(state(pane), State::Failed(_)));
        self.store.is_listed()
            && !self.details.read(cx).is_reading()
            && self.server != ServerState::Starting
            && self.panes.values().all(rests)
            && (self.prompted() || has_failed)
    }

    pub fn flush_conversations(&self) {
        assert!(self.store.conversations().flush(LONGEST));
    }

    pub fn pane_of(&self, thread: ThreadId) -> Option<&Entity<Pane>> {
        self.panes.get(&thread)
    }

    pub fn stop_saving(&self) {
        self.store.stop_saving();
    }

    pub fn conversations(&self) -> Conversations {
        self.store.conversations().clone()
    }

    pub fn is_listed(&self) -> bool {
        self.store.is_listed()
    }

    pub fn prompted(&self) -> bool {
        self.dev_prompt.is_none()
    }
}
