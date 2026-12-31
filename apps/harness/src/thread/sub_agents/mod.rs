mod keeping;
pub mod run;

use std::sync::Arc;
use std::time::{SystemTime, UNIX_EPOCH};

use serde::Deserialize;

use super::Thread;
use super::tool_call::run::WorkerRun;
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

    pub fn run(&self, id: &str) -> Option<&Run> {
        self.sub_agents.run(id)
    }

    pub fn worker_run(&self, id: &str) -> Option<&WorkerRun> {
        let own = self.transcript.worker_run(id);
        own.or_else(|| self.sub_agents.worker_run(id))
    }

    pub fn redraw_in_run(&mut self, id: &str, tool: &str) {
        self.sub_agents.redraw(id, tool);
    }

    pub(super) fn stop_sub_agents(&mut self) {
        self.sub_agents.stop();
    }
}
