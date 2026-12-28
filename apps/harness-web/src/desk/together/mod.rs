mod asking;
mod finding;
mod groups;
pub mod notes;
mod notes_editor;
mod placing;
mod settling;

use crate::desk::windows::Window;
use crate::desk::{Desk, WindowName};
use crate::link::around::together::{Finding, Reach};
use crate::link::intent::Intent;
use crate::link::outlet::together::Together;
use crate::store::record::GroupId;
use crate::thread::ThreadId;
pub use asking::Question;
pub use finding::View;

#[derive(Default)]
pub struct InWindow {
    search: String,
    is_settled: bool,
    weighed: Option<ThreadId>,
    reach: Option<Reach>,
    waits_for_folder: Option<GroupId>,
}

impl Desk {
    pub(in crate::desk) fn intend_together(&mut self, name: WindowName, intent: Intent) {
        match intent {
            Intent::FoldThread { thread, is_folded } => self.fold(ThreadId(thread), is_folded),
            Intent::Move { thread, place } => self.move_thread(ThreadId(thread), place.into()),
            Intent::AskParent { thread } => self.ask_parent(name, ThreadId(thread)),
            Intent::Choose { dialog, parent } => self.chosen(name, dialog, ThreadId(parent)),
            Intent::Weigh { thread } => self.weigh(name, thread.map(ThreadId)),
            Intent::NewUnder { thread } => self.start_under(name, ThreadId(thread)),
            Intent::NewIn { group } => self.start_in_group(name, GroupId(group)),
            Intent::NewGroup { with } => self.ask_new_group(name, with.map(ThreadId)),
            Intent::RenameGroup { group } => self.ask_group_name(name, GroupId(group)),
            Intent::MoveGroup { group, step } => self.move_group(GroupId(group), &step),
            Intent::DeleteGroup { group } => self.ask_to_delete_group(name, GroupId(group)),
            Intent::Settle { thread } => self.ask_to_settle(name, ThreadId(thread)),
            Intent::BringBack { thread } => self.bring_back(ThreadId(thread)),
            Intent::ShowSettled { is_shown } => self.show_settled(name, is_shown),
            Intent::Search { text } => self.search(name, text),
            Intent::OpenNotes { group } => self.open_notes(name, GroupId(group)),
            Intent::Notes { dialog, step } => self.take_notes_step(name, dialog, step),
            _ => {}
        }
    }

    pub(in crate::desk) fn together_of(&self, window: &Window) -> Together {
        let InWindow {
            search,
            is_settled,
            reach,
            ..
        } = &window.together;
        Together {
            finding: Finding {
                settled: self.count_settled(),
                is_settled: *is_settled,
                search: search.clone(),
            },
            reach: reach.clone(),
        }
    }
}
