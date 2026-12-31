use crate::link::change::{
    WorkerChanges, WorkerCommandEnd, WorkerFile, WorkerFileFate, WorkerItem, WorkerProgress,
    WorkerRun, WorkerState, WorkerStepEnd,
};
use crate::server::event::FileFate;
use crate::thread::tool_call::run;

impl From<&run::RunProgress> for WorkerProgress {
    fn from(progress: &run::RunProgress) -> Self {
        Self {
            done: progress.done,
            total: progress.total,
            label: progress.label.clone(),
        }
    }
}

impl From<&run::StepEnd> for WorkerStepEnd {
    fn from(end: &run::StepEnd) -> Self {
        Self {
            ok: end.ok,
            ms: end.ms,
            error: end.error.clone(),
        }
    }
}

impl From<&run::CommandEnd> for WorkerCommandEnd {
    fn from(end: &run::CommandEnd) -> Self {
        Self {
            code: end.code,
            ms: end.ms,
            characters: end.characters,
        }
    }
}

impl From<run::RunState> for WorkerState {
    fn from(state: run::RunState) -> Self {
        match state {
            run::RunState::Asked => Self::Asked,
            run::RunState::Running => Self::Running,
            run::RunState::Ok => Self::Ok,
            run::RunState::Failed => Self::Failed,
            run::RunState::Stopped => Self::Stopped,
            run::RunState::Refused => Self::Refused,
            run::RunState::Lost => Self::Lost,
        }
    }
}

impl From<&run::RunItem> for WorkerItem {
    fn from(item: &run::RunItem) -> Self {
        match item {
            run::RunItem::Step {
                number,
                parent,
                name,
                started,
                progress,
                ended,
            } => Self::Step {
                number: *number,
                parent: *parent,
                name: name.clone(),
                started: *started,
                progress: progress.as_ref().map(Into::into),
                ended: ended.as_ref().map(Into::into),
            },
            run::RunItem::Command {
                number,
                parent,
                text,
                started,
                line,
                ended,
            } => Self::Command {
                number: *number,
                parent: *parent,
                text: text.clone(),
                started: *started,
                line: line.clone(),
                ended: ended.as_ref().map(Into::into),
            },
            run::RunItem::Log { parent, at, text } => Self::Log {
                parent: *parent,
                at: *at,
                text: text.clone(),
            },
            run::RunItem::Refusal {
                parent,
                at,
                what,
                reason,
            } => Self::Refusal {
                parent: *parent,
                at: *at,
                what: what.clone(),
                reason: reason.clone(),
            },
        }
    }
}

impl From<FileFate> for WorkerFileFate {
    fn from(what: FileFate) -> Self {
        match what {
            FileFate::Changed => Self::Changed,
            FileFate::Made => Self::Made,
            FileFate::Deleted => Self::Deleted,
        }
    }
}

impl From<&run::RunFile> for WorkerFile {
    fn from(file: &run::RunFile) -> Self {
        let path = file.path.display().to_string();
        Self {
            shown: path.clone(),
            path,
            what: file.what.into(),
            has_diff: file.diff.is_some(),
            withheld: file.withheld.clone(),
        }
    }
}

impl From<&run::RunChanges> for WorkerChanges {
    fn from(changes: &run::RunChanges) -> Self {
        Self {
            files: changes.files.iter().map(Into::into).collect(),
            left_out: changes.left_out,
            problem: changes.problem.clone(),
        }
    }
}

impl From<&run::WorkerRun> for WorkerRun {
    fn from(run: &run::WorkerRun) -> Self {
        Self {
            name: run.name.clone(),
            state: run.state.into(),
            started: run.started,
            ms: run.ms,
            progress: run.progress.as_ref().map(Into::into),
            result: run.result.clone(),
            error: run.error.clone(),
            items: run.items.iter().map(Into::into).collect(),
            left_out: run.left_out,
            changes: run.changes.as_ref().map(Into::into),
        }
    }
}
