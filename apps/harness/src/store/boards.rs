use std::path::{Path, PathBuf};

use super::record::{GroupId, Saved};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum GroupBy {
    #[default]
    None,
    Project,
    Group,
}

#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub enum BoardKey {
    Folder(PathBuf),
    Group(GroupId),
    NoGroup,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Boards {
    pub group_by: GroupBy,
    pub order: Vec<BoardKey>,
    pub folded: Vec<BoardKey>,
}

impl Boards {
    pub fn is_folded(&self, key: &BoardKey) -> bool {
        self.folded.contains(key)
    }

    pub fn fold(&mut self, key: &BoardKey, is_folded: bool) {
        self.folded.retain(|folded| folded != key);
        if is_folded {
            self.folded.push(key.clone());
        }
    }

    pub fn put_at(&mut self, key: &BoardKey, target: &BoardKey) {
        let place = |wanted: &BoardKey| self.order.iter().position(|known| known == wanted);
        if let Some((from, to)) = place(key).zip(place(target)) {
            let moved = self.order.remove(from);
            self.order.insert(to, moved);
        }
    }

    fn forget(&mut self, is_gone: impl Fn(&BoardKey) -> bool) {
        self.order.retain(|key| !is_gone(key));
        self.folded.retain(|key| !is_gone(key));
    }
}

impl Saved {
    pub(super) fn forget_folder_board(&mut self, folder: &Path) {
        self.boards
            .forget(|key| matches!(key, BoardKey::Folder(known) if known == folder));
    }

    pub(super) fn forget_group_boards(&mut self) {
        let Self { boards, groups, .. } = self;
        boards.forget(|key| match key {
            BoardKey::Group(group) => !groups.iter().any(|known| known.id == *group),
            BoardKey::Folder(_) | BoardKey::NoGroup => false,
        });
    }
}
