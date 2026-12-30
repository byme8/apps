use ts_rs::{Config, TS};

use super::declared;
use crate::link::intent::{Choice, Decision, Intent, PickedAnswer, Typed, TypedAnswer, Walk};
use crate::link::scope::Scope;

pub fn all(config: &Config) -> Vec<String> {
    declared![
        config,
        Intent,
        Typed,
        PickedAnswer,
        TypedAnswer,
        Choice,
        Walk,
        Decision,
        Scope
    ]
}
