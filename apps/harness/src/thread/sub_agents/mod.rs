mod keeping;
pub mod run;

use std::sync::Arc;
use std::time::{SystemTime, UNIX_EPOCH};

use serde::Deserialize;

use super::Thread;
pub use keeping::KeptRun;
use run::Run;
pub use run::SubAgents;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum SubAgentState {
    Working,
    Done,
    Failed,
    Stopped,
}

#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
pub struct SubAgent {
    pub id: String,
    pub name: String,
    pub kind: Option<String>,
    pub state: SubAgentState,
    pub started: u64,
    pub ended: Option<u64>,
    pub context: Option<u64>,
    pub doing: Option<String>,
}

pub fn now() -> u64 {
    let since = SystemTime::now().duration_since(UNIX_EPOCH);
    since.map_or(0, |since| since.as_millis() as u64)
}

impl SubAgent {
    pub fn is_working(&self) -> bool {
        self.state == SubAgentState::Working
    }

    pub fn lasted(&self, now: u64) -> u64 {
        self.ended.unwrap_or(now).saturating_sub(self.started)
    }

    fn stopped(self, at: u64) -> Self {
        if !self.is_working() {
            return self;
        }
        Self {
            state: SubAgentState::Stopped,
            ended: Some(at),
            doing: None,
            ..self
        }
    }
}

impl Thread {
    pub fn sub_agents(&self) -> &Arc<[SubAgent]> {
        self.sub_agents.list()
    }

    pub fn open_sub_agent(&mut self, id: &str) -> bool {
        self.sub_agents.open(id)
    }

    pub fn leave_sub_agent(&mut self) {
        self.sub_agents.leave();
    }

    pub fn opened_sub_agent(&self) -> Option<&Run> {
        self.sub_agents.opened()
    }

    pub(super) fn stop_sub_agents(&mut self) {
        self.sub_agents.stop();
    }
}
