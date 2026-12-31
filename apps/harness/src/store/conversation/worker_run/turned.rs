use super::super::convert::into_each;
use super::{StoredRunItem, StoredWorkerRun};
use crate::thread::tool_call::run::{RunItem, WorkerRun};

impl From<WorkerRun> for StoredWorkerRun {
    fn from(one: WorkerRun) -> Self {
        let WorkerRun {
            id,
            name,
            script,
            state,
            started,
            ms,
            progress,
            result,
            error,
            items,
            left_out,
            changes,
        } = one;
        Self {
            id,
            name,
            script,
            state: state.into(),
            started,
            ms,
            progress: progress.map(Into::into),
            result,
            error,
            items: into_each(items),
            left_out,
            changes: changes.map(Into::into),
        }
    }
}

impl From<StoredWorkerRun> for WorkerRun {
    fn from(one: StoredWorkerRun) -> Self {
        let StoredWorkerRun {
            id,
            name,
            script,
            state,
            started,
            ms,
            progress,
            result,
            error,
            items,
            left_out,
            changes,
        } = one;
        Self {
            id,
            name,
            script,
            state: state.into(),
            started,
            ms,
            progress: progress.map(Into::into),
            result,
            error,
            items: into_each(items),
            left_out,
            changes: changes.map(Into::into),
        }
    }
}

impl From<RunItem> for StoredRunItem {
    fn from(one: RunItem) -> Self {
        match one {
            RunItem::Step {
                number,
                parent,
                name,
                started,
                progress,
                ended,
            } => Self::Step {
                number,
                parent,
                name,
                started,
                progress: progress.map(Into::into),
                ended: ended.map(Into::into),
            },
            RunItem::Command {
                number,
                parent,
                text,
                started,
                line,
                ended,
            } => Self::Command {
                number,
                parent,
                text,
                started,
                line,
                ended: ended.map(Into::into),
            },
            RunItem::Log { parent, at, text } => Self::Log { parent, at, text },
            RunItem::Refusal {
                parent,
                at,
                what,
                reason,
            } => Self::Refusal {
                parent,
                at,
                what,
                reason,
            },
        }
    }
}

impl From<StoredRunItem> for RunItem {
    fn from(one: StoredRunItem) -> Self {
        match one {
            StoredRunItem::Step {
                number,
                parent,
                name,
                started,
                progress,
                ended,
            } => Self::Step {
                number,
                parent,
                name,
                started,
                progress: progress.map(Into::into),
                ended: ended.map(Into::into),
            },
            StoredRunItem::Command {
                number,
                parent,
                text,
                started,
                line,
                ended,
            } => Self::Command {
                number,
                parent,
                text,
                started,
                line,
                ended: ended.map(Into::into),
            },
            StoredRunItem::Log { parent, at, text } => Self::Log { parent, at, text },
            StoredRunItem::Refusal {
                parent,
                at,
                what,
                reason,
            } => Self::Refusal {
                parent,
                at,
                what,
                reason,
            },
        }
    }
}
