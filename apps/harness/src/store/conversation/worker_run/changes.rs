use super::super::convert::into_each;
use super::{StoredRunChanges, StoredRunFile};
use crate::thread::tool_call::run::{RunChanges, RunFile};

impl From<RunFile> for StoredRunFile {
    fn from(file: RunFile) -> Self {
        Self {
            path: file.path,
            what: file.what.into(),
            diff: file.diff.map(Into::into),
            withheld: file.withheld,
        }
    }
}

impl From<StoredRunFile> for RunFile {
    fn from(file: StoredRunFile) -> Self {
        Self {
            path: file.path,
            what: file.what.into(),
            diff: file.diff.map(Into::into),
            withheld: file.withheld,
        }
    }
}

impl From<RunChanges> for StoredRunChanges {
    fn from(one: RunChanges) -> Self {
        Self {
            files: into_each(one.files),
            left_out: one.left_out,
            problem: one.problem,
        }
    }
}

impl From<StoredRunChanges> for RunChanges {
    fn from(one: StoredRunChanges) -> Self {
        Self {
            files: into_each(one.files),
            left_out: one.left_out,
            problem: one.problem,
        }
    }
}
