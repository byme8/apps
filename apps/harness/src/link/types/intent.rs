use ts_rs::{Config, TS};

use super::declared;
use crate::link::intent::{Choice, Decision, Intent, Typed, Walk};
use crate::link::scope::Scope;

pub fn all(config: &Config) -> Vec<String> {
    declared![config, Intent, Typed, Choice, Walk, Decision, Scope]
}
