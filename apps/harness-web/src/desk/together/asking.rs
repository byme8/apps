use super::notes_editor::NotesEditor;
use crate::desk::asking::DialogKind;
use crate::desk::{Desk, WindowName};
use crate::link::intent::Decision;
use crate::list::words::{Asked, Below, Named};
use crate::store::record::GroupId;
use crate::thread::ThreadId;

pub enum Question {
    Settle {
        thread: ThreadId,
        below: Vec<ThreadId>,
    },
    NewGroup {
        with: Option<ThreadId>,
    },
    RenameGroup(GroupId),
    DeleteGroup(GroupId),
    Parent(ThreadId),
    Notes(Box<NotesEditor>),
}

impl Desk {
    pub(in crate::desk) fn decided_together(
        &mut self,
        name: WindowName,
        question: Question,
        choice: Decision,
    ) {
        match (question, choice) {
            (_, Decision::Cancel) => {}
            (Question::Settle { thread, .. }, Decision::OnlyThis) => {
                self.settle_threads(name, &[thread]);
            }
            (Question::Settle { thread, below }, Decision::Confirm) => {
                self.settle_tree(name, thread, &below);
            }
            (Question::DeleteGroup(group), Decision::Confirm) => self.delete_group(group),
            _ => {}
        }
    }

    pub(super) fn ask_to_settle(&mut self, name: WindowName, thread: ThreadId) {
        let record = self
            .store
            .thread(thread)
            .filter(|record| record.is_listed());
        let Some(record) = record.filter(|_| !self.is_asking(name) && !self.is_active(thread))
        else {
            return;
        };
        let named = Named::of(record);
        let below = self.store.saved().listed_below(thread);
        let resting = below.iter().copied().filter(|id| !self.is_active(*id));
        let resting: Vec<ThreadId> = resting.collect();
        if resting.is_empty() {
            self.settle_threads(name, &[thread]);
            return;
        }
        let told = below.iter().filter_map(|id| {
            Some(Below {
                thread: Named::of(self.store.thread(*id)?),
                working: !resting.contains(id),
                unsent: false,
                settled: false,
            })
        });
        let asked = Asked::SettleTree {
            thread: named,
            below: told.collect(),
        };
        let question = Question::Settle {
            thread,
            below: resting,
        };
        self.ask(name, DialogKind::Together(question), |number| {
            asked.dialog(number)
        });
    }

    fn settle_tree(&mut self, name: WindowName, thread: ThreadId, asked: &[ThreadId]) {
        let mut settled = self.store.saved().listed_below(thread);
        settled.retain(|below| asked.contains(below));
        settled.insert(0, thread);
        self.settle_threads(name, &settled);
    }
}
