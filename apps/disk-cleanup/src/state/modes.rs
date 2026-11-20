use std::cmp::Reverse;
use std::collections::HashMap;
use std::ops::Deref;
use std::rc::Rc;

use crate::tree::{NodeId, Tree};

#[derive(Clone, Copy, PartialEq, Eq, Default, Debug)]
pub enum DevView {
    #[default]
    Off,
    Structure,
    Issues,
}

impl DevView {
    pub const VARIABLE: &str = "UI_KIT_INSPECT";

    pub fn from_env() -> Self {
        match std::env::var(Self::VARIABLE)
            .unwrap_or_default()
            .trim()
            .to_ascii_lowercase()
            .as_str()
        {
            "structure" => Self::Structure,
            "issues" => Self::Issues,
            _ => Self::Off,
        }
    }

    pub fn next(self) -> Self {
        match self {
            Self::Off => Self::Structure,
            Self::Structure => Self::Issues,
            Self::Issues => Self::Off,
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Default, Debug)]
pub enum SortMode {
    #[default]
    Size,
    Name,
    Modified,
}

impl SortMode {
    pub fn next(self) -> Self {
        match self {
            Self::Size => Self::Name,
            Self::Name => Self::Modified,
            Self::Modified => Self::Size,
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::Size => "Size ↓",
            Self::Name => "Name",
            Self::Modified => "Modified ↓",
        }
    }

    pub fn describe(self) -> &'static str {
        match self {
            Self::Size => "size, largest first",
            Self::Name => "name, A to Z",
            Self::Modified => "date modified, newest first",
        }
    }
}

pub(super) type SortedChildren = HashMap<NodeId, (SortMode, Rc<[NodeId]>)>;

pub enum Children<'t> {
    Tree(&'t [NodeId]),
    Sorted(Rc<[NodeId]>),
}

impl Deref for Children<'_> {
    type Target = [NodeId];

    fn deref(&self) -> &[NodeId] {
        match self {
            Children::Tree(ids) => ids,
            Children::Sorted(ids) => ids,
        }
    }
}

pub(super) fn sort_children(tree: &Tree, ids: &[NodeId], mode: SortMode) -> Vec<NodeId> {
    let mut ids = ids.to_vec();
    match mode {
        SortMode::Size => {}
        SortMode::Name => ids.sort_by_cached_key(|&id| tree.get(id).name.to_lowercase()),
        SortMode::Modified => ids.sort_by_key(|&id| Reverse(tree.get(id).modified)),
    }
    ids
}
