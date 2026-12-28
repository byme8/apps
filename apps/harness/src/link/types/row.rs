use ts_rs::{Config, TS};

use super::declared;
use crate::link::change::{
    Asks, Counts, Entry, Outcome, Row, Run, Shape, Step, StepProgress, ToolKind, Voice,
};

pub fn all(config: &Config) -> Vec<String> {
    declared![
        config,
        Entry,
        Row,
        Voice,
        ToolKind,
        Outcome,
        Asks,
        Counts,
        Step,
        StepProgress,
        Run,
        Shape
    ]
}
