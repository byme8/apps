use ts_rs::{Config, TS};

use super::declared;
use crate::link::threads::{
    Dialog, Folder, Head, ListEntry, ListItem, Listed, Mark, Note, ThreadItem,
};

pub fn all(config: &Config) -> Vec<String> {
    declared![
        config, ListEntry, ListItem, ThreadItem, Mark, Head, Folder, Note, Dialog, Listed
    ]
}
