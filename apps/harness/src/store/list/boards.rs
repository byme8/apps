use super::entities::{StoredBoardKey, StoredBoards, StoredGroupBy};
use crate::store::boards::{BoardKey, Boards, GroupBy};
use crate::store::record::GroupId;

impl From<&BoardKey> for StoredBoardKey {
    fn from(key: &BoardKey) -> Self {
        match key {
            BoardKey::Folder(folder) => Self::Folder(folder.clone()),
            BoardKey::Group(group) => Self::Group(group.0),
            BoardKey::NoGroup => Self::NoGroup,
        }
    }
}

impl From<StoredBoardKey> for BoardKey {
    fn from(stored: StoredBoardKey) -> Self {
        match stored {
            StoredBoardKey::Folder(folder) => Self::Folder(folder),
            StoredBoardKey::Group(group) => Self::Group(GroupId(group)),
            StoredBoardKey::NoGroup => Self::NoGroup,
        }
    }
}

impl From<&Boards> for StoredBoards {
    fn from(boards: &Boards) -> Self {
        Self {
            group_by: match boards.group_by {
                GroupBy::None => StoredGroupBy::None,
                GroupBy::Project => StoredGroupBy::Project,
                GroupBy::Group => StoredGroupBy::Group,
            },
            order: boards.order.iter().map(StoredBoardKey::from).collect(),
            folded: boards.folded.iter().map(StoredBoardKey::from).collect(),
        }
    }
}

impl From<StoredBoards> for Boards {
    fn from(stored: StoredBoards) -> Self {
        Self {
            group_by: match stored.group_by {
                StoredGroupBy::None => GroupBy::None,
                StoredGroupBy::Project => GroupBy::Project,
                StoredGroupBy::Group => GroupBy::Group,
            },
            order: stored.order.into_iter().map(BoardKey::from).collect(),
            folded: stored.folded.into_iter().map(BoardKey::from).collect(),
        }
    }
}
