use ts_rs::{Config, TS};

use super::declared;
use crate::link::change::{
    Asks, Counts, Entry, Outcome, Receipt, Row, Run, Shape, Step, StepProgress, ToolKind, Voice,
    WorkerChanges, WorkerCommandEnd, WorkerFile, WorkerFileFate, WorkerItem, WorkerProgress,
    WorkerRun, WorkerState, WorkerStepEnd,
};

pub fn all(config: &Config) -> Vec<String> {
    declared![
        config,
        Entry,
        Row,
        Voice,
        Receipt,
        ToolKind,
        Outcome,
        Asks,
        Counts,
        Step,
        StepProgress,
        Run,
        Shape,
        WorkerRun,
        WorkerState,
        WorkerProgress,
        WorkerItem,
        WorkerStepEnd,
        WorkerCommandEnd,
        WorkerChanges,
        WorkerFile,
        WorkerFileFate
    ]
}
