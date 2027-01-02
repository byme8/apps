mod default_mode;
mod modes;
mod programs;

use super::talk::Talk;
use super::{Desk, WindowName};
use crate::harness::NEW_FOLDER;
use crate::link::beside::settings::{Settings, SettingsAct};
use crate::server::ServerState;

const NO_AGENTS: &str = "Shown once the agent server runs.";
const NONE_READY: &str = "Shown once an agent is ready.";
const NOT_CHECKED: &str = "Checked once the agent server runs.";

#[derive(Default)]
pub struct Checking {
    is_asked: bool,
}

impl Desk {
    pub(in crate::desk) fn intend_settings(&mut self, act: SettingsAct) {
        match act {
            SettingsAct::CheckAgain => self.check_again(),
            SettingsAct::DefaultMode { harness, mode } => self.set_default_mode(&harness, mode),
            SettingsAct::Appearance { appearance } => self.choose_appearance(appearance),
            SettingsAct::Devices { act } => self.act_on_devices(&act),
        }
    }

    fn is_checking(&self) -> bool {
        self.settings.is_asked || self.server == ServerState::Starting
    }

    pub(in crate::desk) fn check_again(&mut self) {
        if self.is_checking() {
            return;
        }
        self.settings.is_asked = self.connection.is_some();
        self.reconnect();
        if !self.settings.is_asked
            && let Some(thread) = self.open_in(WindowName::Main)
        {
            self.with_thread(thread, Talk::retry);
        }
    }

    pub(in crate::desk) fn harnesses_checked(&mut self) {
        self.settings.is_asked = false;
    }

    fn knows_harnesses(&self) -> bool {
        let answers = matches!(self.server, ServerState::Starting | ServerState::Running);
        answers && !self.harnesses.is_empty()
    }

    pub(in crate::desk) fn settings_shown(&self) -> Settings {
        let is_known = self.knows_harnesses();
        let known = if is_known {
            self.harnesses.as_slice()
        } else {
            &[]
        };
        let chosen = &self.store.saved().default_modes;
        let ready = known.iter().filter(|harness| harness.is_ready());
        let modes: Vec<_> = ready
            .map(|harness| modes::row(harness, chosen.get(&harness.id).map(String::as_str)))
            .collect();
        let is_lacking = self.server == ServerState::RuntimeMissing
            || self.harnesses.iter().any(|h| h.problem().is_some());
        let why = if is_known { NONE_READY } else { NO_AGENTS };
        Settings {
            devices: self.devices_shown(),
            appearance: self.follower.theme(),
            no_modes: modes.is_empty().then(|| why.to_string()),
            modes,
            server: programs::server(&self.server, &self.survey),
            harnesses: known.iter().map(programs::agent).collect(),
            no_harnesses: (!is_known).then(|| NOT_CHECKED.to_string()),
            is_checking: self.is_checking(),
            hint: is_lacking.then(|| NEW_FOLDER.to_string()),
        }
    }
}
