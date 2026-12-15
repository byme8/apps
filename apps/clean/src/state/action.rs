use std::path::PathBuf;

use crate::tree::NodeId;

pub enum Action {
    Select { col: usize, id: NodeId },
    Open(NodeId),
    Reveal(NodeId),
    ToggleMark(NodeId),
    FocusHere(NodeId),
    GoTo(NodeId),
    Rescan(NodeId),
    Delete(Vec<NodeId>, bool),
    CopyPath(NodeId),
    CycleSort { folder: NodeId, reveal_focus: bool },
    ClearMarked,
    Scan(PathBuf),
    RescanAll,
    CancelScan,
    ConfirmDelete,
    CancelDelete,
    SetPermanent(bool),
    SetConfirmRisky(bool),
    ShowErrors(bool),
    ClearErrors,
}

impl Action {
    pub fn needs_idle(&self) -> bool {
        matches!(
            self,
            Self::Delete(..)
                | Self::ConfirmDelete
                | Self::Rescan(_)
                | Self::RescanAll
                | Self::Scan(_)
        )
    }

    pub fn is_dialog(&self) -> bool {
        matches!(
            self,
            Self::ConfirmDelete
                | Self::CancelDelete
                | Self::SetPermanent(_)
                | Self::SetConfirmRisky(_)
        )
    }

    pub fn node_ids(&self) -> impl Iterator<Item = NodeId> + '_ {
        let (one, many): (Option<NodeId>, &[NodeId]) = match self {
            Self::Select { id, .. }
            | Self::Open(id)
            | Self::Reveal(id)
            | Self::ToggleMark(id)
            | Self::FocusHere(id)
            | Self::GoTo(id)
            | Self::Rescan(id)
            | Self::CopyPath(id)
            | Self::CycleSort { folder: id, .. } => (Some(*id), &[]),
            Self::Delete(items, _) => (None, items),
            _ => (None, &[]),
        };
        one.into_iter().chain(many.iter().copied())
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Nav {
    Up,
    Down,
    Home,
    End,
    PageUp,
    PageDown,
}

pub enum WelcomeChoice {
    Drive(PathBuf),
    PickFolder,
}
