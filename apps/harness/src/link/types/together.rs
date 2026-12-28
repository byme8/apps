use ts_rs::{Config, TS};

use super::declared;
use crate::link::around::together::{
    Finding, GroupItem, GroupPlace, GroupStep, NotesDialog, NotesStep, Parent, Place, Placed,
    Reach, Theirs, Writer,
};

pub fn all(config: &Config) -> Vec<String> {
    declared![
        config,
        Place,
        GroupStep,
        NotesStep,
        Placed,
        GroupItem,
        GroupPlace,
        Reach,
        Finding,
        Parent,
        Theirs,
        NotesDialog,
        Writer
    ]
}
