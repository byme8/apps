use ts_rs::{Config, TS};

use super::declared;
use crate::link::threads::{
    Dialog, Folder, Head, ListEntry, ListItem, Listed, Mark, Note, RunItem, ThreadItem, ThreadTitle,
};

pub fn all(config: &Config) -> Vec<String> {
    declared![
        config,
        ListEntry,
        ListItem,
        ThreadItem,
        RunItem,
        Mark,
        Head,
        Folder,
        Note,
        Dialog,
        Listed,
        ThreadTitle
    ]
}
