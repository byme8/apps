use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::Arc;

use crate::desk::Desk;
use crate::link::around::board::{BoardBy, BoardCard, BoardLane, BoardLanes, BoardStep};
use crate::list::model::folder_name;
use crate::list::tree::groups_of;
use crate::store::boards::{BoardKey, GroupBy};
use crate::store::record::{GroupId, Record, Saved};
use crate::thread::ThreadId;

const NO_GROUP: &str = "No group";

pub type FolderNames = HashMap<PathBuf, Arc<str>>;
pub type Lanes = HashMap<String, (BoardKey, String)>;

impl From<GroupBy> for BoardBy {
    fn from(by: GroupBy) -> Self {
        match by {
            GroupBy::None => Self::None,
            GroupBy::Project => Self::Project,
            GroupBy::Group => Self::Group,
        }
    }
}

impl From<BoardBy> for GroupBy {
    fn from(by: BoardBy) -> Self {
        match by {
            BoardBy::None => Self::None,
            BoardBy::Project => Self::Project,
            BoardBy::Group => Self::Group,
        }
    }
}

fn text_of(key: &BoardKey) -> String {
    match key {
        BoardKey::Folder(folder) => format!("p:{}", folder.display()),
        BoardKey::Group(group) => format!("g:{}", group.0),
        BoardKey::NoGroup => "g:".to_string(),
    }
}

pub fn name_of_folder(names: &FolderNames, record: &Record) -> String {
    let known = names.get(&record.folder).cloned();
    known
        .unwrap_or_else(|| folder_name(&record.folder))
        .to_string()
}

pub struct Grouping<'a> {
    saved: &'a Saved,
    names: &'a FolderNames,
    groups: HashMap<ThreadId, GroupId>,
    lanes: Lanes,
}

impl<'a> Grouping<'a> {
    pub fn of(saved: &'a Saved, names: &'a FolderNames) -> Self {
        let groups = match saved.boards.group_by {
            GroupBy::Group => groups_of(saved),
            GroupBy::None | GroupBy::Project => HashMap::new(),
        };
        Self {
            saved,
            names,
            groups,
            lanes: Lanes::new(),
        }
    }

    pub fn is_by_project(&self) -> bool {
        self.saved.boards.group_by == GroupBy::Project
    }

    fn lane_of(&self, record: &Record) -> Option<(BoardKey, String)> {
        match self.saved.boards.group_by {
            GroupBy::None => None,
            GroupBy::Project => {
                let key = BoardKey::Folder(record.folder.clone());
                Some((key, name_of_folder(self.names, record)))
            }
            GroupBy::Group => {
                let group = self.groups.get(&record.id);
                let group = group.and_then(|group| self.saved.group(*group));
                Some(match group {
                    Some(group) => (BoardKey::Group(group.id), group.name.clone()),
                    None => (BoardKey::NoGroup, NO_GROUP.to_string()),
                })
            }
        }
    }

    pub fn board_of(&mut self, holder: &Record) -> Option<String> {
        let lane = self.lane_of(holder)?;
        let text = text_of(&lane.0);
        self.lanes.entry(text.clone()).or_insert(lane);
        Some(text)
    }

    pub fn into_lanes(self) -> Lanes {
        self.lanes
    }
}

fn by_name((key, name): &(BoardKey, String)) -> (bool, String, String) {
    (*key == BoardKey::NoGroup, name.to_lowercase(), text_of(key))
}

impl Desk {
    pub(super) fn make_lanes(&mut self, mut found: Lanes) -> BoardLanes {
        let boards = &self.store.saved().boards;
        let is_new = |key: &BoardKey| !boards.order.contains(key);
        let new = found.values().filter(|(key, _)| is_new(key));
        let mut new: Vec<(BoardKey, String)> = new.cloned().collect();
        new.sort_by_key(by_name);
        if !new.is_empty() {
            let new = new.into_iter().map(|(key, _)| key);
            self.store.change(|saved| saved.boards.order.extend(new));
        }
        let boards = &self.store.saved().boards;
        let lanes = boards.order.iter().filter_map(|key| {
            let board = text_of(key);
            let (_, name) = found.remove(&board)?;
            Some(BoardLane {
                board,
                name,
                is_folded: boards.is_folded(key),
            })
        });
        BoardLanes {
            by: boards.group_by.into(),
            lanes: lanes.collect(),
        }
    }

    fn key_of_board(&self, board: &str) -> Option<BoardKey> {
        let mut known = self.store.saved().boards.order.iter();
        known.find(|key| text_of(key) == board).cloned()
    }

    pub(super) fn group_boards(&mut self, by: BoardBy) {
        self.store.change(|saved| saved.boards.group_by = by.into());
    }

    pub(super) fn fold_board(&mut self, board: &str, is_folded: bool) {
        if let Some(key) = self.key_of_board(board) {
            self.store
                .change(|saved| saved.boards.fold(&key, is_folded));
        }
    }

    fn beside(&self, board: &str, by: isize) -> Option<&str> {
        let lanes = &self.listing.lanes.lanes;
        let at = lanes.iter().position(|lane| lane.board == board)?;
        let beside = lanes.get(at.checked_add_signed(by)?)?;
        Some(&beside.board)
    }

    pub(super) fn move_board(&mut self, board: &str, step: &BoardStep) {
        self.refresh_list();
        let target = match step {
            BoardStep::Up => self.beside(board, -1),
            BoardStep::Down => self.beside(board, 1),
            BoardStep::At { board } => Some(board.as_str()),
        };
        let target = target.and_then(|target| self.key_of_board(target));
        if let Some((key, target)) = self.key_of_board(board).zip(target) {
            self.store
                .change(|saved| saved.boards.put_at(&key, &target));
        }
    }
}

pub fn sort_by_lane(cards: &mut [BoardCard], lanes: &[BoardLane]) {
    let places = lanes.iter().enumerate();
    let places: HashMap<&str, usize> = places.map(|(at, lane)| (&*lane.board, at)).collect();
    cards.sort_by_key(|card| places.get(card.board.as_deref()?).copied());
}
