use super::Intent;
use crate::link::around::together::NotesStep;
use crate::link::compose::message_box::BoxAct;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Stage {
    Large,
    Together,
    Around,
    Beside,
    Thread,
}

impl Intent {
    pub fn carries_work(&self) -> bool {
        let is_act = |act: &BoxAct| {
            matches!(
                act,
                BoxAct::TypeEdit { .. }
                    | BoxAct::KeepEdit { .. }
                    | BoxAct::Inserted { .. }
                    | BoxAct::Upload { .. }
            )
        };
        match self {
            Self::Typed(_) | Self::Send(_) | Self::Flushed { .. } | Self::Comment { .. } => true,
            Self::Compose { act, .. } => is_act(act),
            Self::Notes { step, .. } => {
                matches!(step, NotesStep::Typed { .. } | NotesStep::Save { .. })
            }
            _ => false,
        }
    }

    pub fn is_heard_while_leaving(&self) -> bool {
        matches!(self, Self::Again) || self.carries_work()
    }

    pub fn stage(&self) -> Stage {
        match self {
            Self::OpenPage { .. }
            | Self::OpenFile { .. }
            | Self::CloseLarge { .. }
            | Self::ReloadLarge { .. }
            | Self::OpenSiteOutside { .. } => Stage::Large,
            Self::FoldThread { .. }
            | Self::Move { .. }
            | Self::AskParent { .. }
            | Self::Choose { .. }
            | Self::Weigh { .. }
            | Self::NewUnder { .. }
            | Self::NewIn { .. }
            | Self::NewGroup { .. }
            | Self::RenameGroup { .. }
            | Self::MoveGroup { .. }
            | Self::DeleteGroup { .. }
            | Self::Settle { .. }
            | Self::BringBack { .. }
            | Self::ShowSettled { .. }
            | Self::Search { .. }
            | Self::OpenNotes { .. }
            | Self::Notes { .. } => Stage::Together,
            Self::Show { .. }
            | Self::SidePanel { .. }
            | Self::SidePanelWidth { .. }
            | Self::KeepDetails { .. }
            | Self::WatchDetails { .. }
            | Self::OpenFolder { .. }
            | Self::OpenChanges { .. }
            | Self::StopWork { .. }
            | Self::Board(_)
            | Self::Cite(_)
            | Self::Fork(_)
            | Self::Comment { .. }
            | Self::Uncite { .. } => Stage::Around,
            Self::Terminal { .. }
            | Self::TerminalHeight { .. }
            | Self::Settings { .. }
            | Self::Device(_)
            | Self::Console { .. } => Stage::Beside,
            _ => Stage::Thread,
        }
    }
}
