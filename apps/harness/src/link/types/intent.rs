use ts_rs::{Config, TS};

use super::declared;
use crate::link::intent::{
    AtFolder, Choice, Decision, FolderAct, Intent, Measured, PickedAnswer, Typed, TypedAnswer, Walk,
};
use crate::link::scope::Scope;

pub fn all(config: &Config) -> Vec<String> {
    declared![
        config,
        Intent,
        Typed,
        Measured,
        PickedAnswer,
        TypedAnswer,
        Choice,
        Walk,
        Decision,
        AtFolder,
        FolderAct,
        Scope
    ]
}
