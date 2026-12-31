mod events;

use std::path::PathBuf;

use crate::server::event::{FileDiff, FileFate, RunPatch};

const SCRIPT_KEPT_MS: u64 = 14 * 24 * 60 * 60 * 1000;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RunState {
    Asked,
    Running,
    Ok,
    Failed,
    Stopped,
    Refused,
    Lost,
}

#[derive(Clone, Debug, PartialEq)]
pub struct WorkerRun {
    pub id: Option<String>,
    pub name: String,
    pub script: Option<String>,
    pub state: RunState,
    pub started: Option<u64>,
    pub ms: Option<u64>,
    pub progress: Option<RunProgress>,
    pub result: Option<String>,
    pub error: Option<String>,
    pub items: Vec<RunItem>,
    pub left_out: u64,
    pub changes: Option<RunChanges>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RunChanges {
    pub files: Vec<RunFile>,
    pub left_out: u64,
    pub problem: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RunFile {
    pub path: PathBuf,
    pub what: FileFate,
    pub diff: Option<FileDiff>,
    pub withheld: Option<String>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct RunProgress {
    pub done: f64,
    pub total: f64,
    pub label: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct StepEnd {
    pub ok: bool,
    pub ms: u64,
    pub error: Option<String>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CommandEnd {
    pub code: i64,
    pub ms: u64,
    pub characters: u64,
}

#[derive(Clone, Debug, PartialEq)]
pub enum RunItem {
    Step {
        number: u32,
        parent: u32,
        name: String,
        started: u64,
        progress: Option<RunProgress>,
        ended: Option<StepEnd>,
    },
    Command {
        number: u32,
        parent: u32,
        text: String,
        started: u64,
        line: Option<String>,
        ended: Option<CommandEnd>,
    },
    Log {
        parent: u32,
        at: u64,
        text: String,
    },
    Refusal {
        parent: u32,
        at: u64,
        what: String,
        reason: String,
    },
}

impl RunItem {
    fn last_sign(&self) -> u64 {
        match self {
            Self::Step { started, ended, .. } => started + ended.as_ref().map_or(0, |end| end.ms),
            Self::Command { started, ended, .. } => started + ended.map_or(0, |end| end.ms),
            Self::Log { at, .. } | Self::Refusal { at, .. } => *at,
        }
    }

    fn can_go(&self) -> bool {
        match self {
            Self::Step { ended, .. } => ended.as_ref().is_some_and(|end| end.ok),
            Self::Command { ended, .. } => ended.is_some_and(|end| end.code == 0),
            Self::Log { .. } => true,
            Self::Refusal { .. } => false,
        }
    }
}

impl WorkerRun {
    pub fn new(patch: RunPatch) -> Self {
        let mut run = Self {
            id: None,
            name: String::new(),
            script: None,
            state: RunState::Asked,
            started: None,
            ms: None,
            progress: None,
            result: None,
            error: None,
            items: Vec::new(),
            left_out: 0,
            changes: None,
        };
        run.merge(patch);
        run
    }

    pub fn merge(&mut self, patch: RunPatch) {
        self.id = patch.id.or(self.id.take());
        self.name = patch.name.unwrap_or(std::mem::take(&mut self.name));
        self.script = patch.script.or(self.script.take());
        for event in patch.events {
            self.take(event);
        }
    }

    pub fn files(&self) -> &[RunFile] {
        self.changes.as_ref().map_or(&[], |changes| &changes.files)
    }

    pub fn lose(&mut self) {
        self.close(RunState::Lost);
    }

    pub fn close(&mut self, state: RunState) -> bool {
        let is_running = self.state == RunState::Running;
        if is_running {
            self.state = state;
        }
        is_running
    }

    fn ended(&self) -> Option<u64> {
        let started = self.started?;
        let last = self.items.iter().map(RunItem::last_sign).max();
        Some(match self.ms {
            Some(ms) => started + ms,
            None => last.map_or(started, |last| last.max(started)),
        })
    }

    pub fn date_unstarted(&mut self, now: u64) -> bool {
        let is_undated = self.state == RunState::Asked && self.started.is_none();
        if is_undated {
            self.started = Some(now);
        }
        is_undated
    }

    pub fn forget_old_script(&mut self, now: u64) -> bool {
        let is_open = self.state == RunState::Running;
        let is_old = self
            .ended()
            .is_some_and(|ended| now.saturating_sub(ended) > SCRIPT_KEPT_MS);
        !is_open && is_old && self.script.take().is_some()
    }
}
