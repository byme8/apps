use ts_rs::{Config, TS};

use super::declared;
use crate::link::body::{Body, Part, Sides};
use crate::link::change::{Appearance, Batch, Change};

pub fn all(config: &Config) -> Vec<String> {
    declared![config, Batch, Change, Appearance, Body, Part, Sides]
}
