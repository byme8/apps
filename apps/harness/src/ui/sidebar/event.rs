use std::path::PathBuf;

use super::model::SectionKey;
use crate::store::record::GroupId;
use crate::store::tree::Place;
use crate::thread::ThreadId;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Opening {
    Look,
    Click,
    Enter,
}

pub enum SidebarEvent {
    NewThread,
    NewThreadIn(PathBuf),
    NewThreadInGroup(GroupId),
    NewGroup(String),
    AddFolder,
    RemoveFolder(PathBuf),
    ShowFolders(Vec<PathBuf>),
    LeaveSearch,
    NothingListed,
    Open { thread: ThreadId, by: Opening },
    Toggle(SectionKey),
    Fold(ThreadId, bool),
    CopySession(ThreadId),
    Settle(ThreadId),
    BringBack(ThreadId),
    Remove(ThreadId),
    NewThreadUnder(ThreadId),
    AskParent(ThreadId),
    MoveTo(ThreadId, Place),
    MoveToNew(ThreadId, String),
    RenameThread(ThreadId, String),
    Rename(GroupId, String),
    Notes(GroupId),
    MoveGroup(GroupId, isize),
    Delete(GroupId),
}
