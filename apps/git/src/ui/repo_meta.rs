use std::collections::HashSet;
use std::io;
use std::path::{Path, PathBuf};
use std::time::SystemTime;

use super::flow::FlowState;
use crate::git::cmd::GitResult;
use crate::git::history_scan::{self, Scan};
use crate::git::refs::{self, Refs};
use crate::git::repo::{self, Head};
use crate::git::status::{self, Entry, WorkStatus};
use crate::state_file::Loaded;
use crate::tree_state;

pub struct Meta {
    pub head: Head,
    pub refs: Refs,
    pub work: WorkStatus,
    pub entries: GitResult<Vec<Entry>>,
    pub flow: FlowState,
    pub tree: Option<io::Result<Loaded<HashSet<String>>>>,
    pub scan: GitResult<Scan>,
}

pub fn read_meta(root: &Path, tree_dir: Option<PathBuf>) -> Meta {
    let refs = refs::list(root).unwrap_or_default();
    let at = SystemTime::now();
    let raw = status::raw(root);
    let entries = raw.as_deref().map(status::parse).map_err(Clone::clone);
    Meta {
        scan: raw.and_then(|raw| history_scan::parse(&raw, at)),
        tree: tree_dir.map(|dir| tree_state::load(&dir, root)),
        head: repo::head(root).unwrap_or_default(),
        flow: FlowState::read(root, &refs),
        refs,
        work: entries.as_deref().map(status::counts).unwrap_or_default(),
        entries,
    }
}
