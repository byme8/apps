use super::Question;
use crate::desk::asking::{Asking, DialogKind};
use crate::desk::{Desk, WindowName};
use crate::link::around::together::GroupStep;
use crate::list::naming::Naming;
use crate::list::words::Asked;
use crate::store::record::GroupId;
use crate::thread::ThreadId;

impl Desk {
    pub(super) fn ask_new_group(&mut self, name: WindowName, with: Option<ThreadId>) {
        let main = self.store.saved().apparatus.main;
        if self.store.is_listed() && (with.is_none() || with != main) {
            let what = DialogKind::Together(Question::NewGroup { with });
            self.ask(name, what, |number| {
                Naming::NewGroup.dialog(number, "", None)
            });
        }
    }

    pub(super) fn ask_group_name(&mut self, name: WindowName, group: GroupId) {
        let Some(text) = self.store.saved().group(group).map(|g| g.name.clone()) else {
            return;
        };
        let what = DialogKind::Together(Question::RenameGroup(group));
        self.ask(name, what, |number| {
            Naming::Group(group).dialog(number, &text, None)
        });
    }

    pub(in crate::desk) fn named_together(
        &mut self,
        name: WindowName,
        asking: Asking,
        typed: &str,
    ) {
        let naming = match asking.what {
            DialogKind::Together(Question::NewGroup { .. }) => Naming::NewGroup,
            DialogKind::Together(Question::RenameGroup(group)) => Naming::Group(group),
            _ => return self.put_back(name, asking),
        };
        match (naming.checked_group(typed, self.store.saved()), asking.what) {
            (Err(problem), what) => {
                let number = asking.number;
                let dialog = naming.dialog(number, typed, Some(problem));
                self.put_back(
                    name,
                    Asking {
                        number,
                        what,
                        dialog,
                    },
                );
            }
            (Ok(given), DialogKind::Together(Question::NewGroup { with })) => {
                self.add_group(name, given, with);
            }
            (Ok(given), DialogKind::Together(Question::RenameGroup(group))) => {
                self.regroup(|saved| saved.rename_group(group, given));
            }
            _ => {}
        }
    }

    fn add_group(&mut self, name: WindowName, given: String, with: Option<ThreadId>) {
        self.regroup(|saved| {
            let group = saved.add_group(given);
            if let Some(thread) = with {
                saved.move_thread(thread, Some(group));
            }
        });
        if with.is_none() {
            self.search(name, String::new());
        }
    }

    pub(super) fn move_group(&mut self, group: GroupId, step: &GroupStep) {
        let groups = &self.store.saved().groups;
        let at = |id: GroupId| groups.iter().position(|group| group.id == id);
        let by = match step {
            GroupStep::Up => Some(-1),
            GroupStep::Down => Some(1),
            GroupStep::At { group: target } => {
                let way = at(group).zip(at(GroupId(*target)));
                way.map(|(from, to)| to as isize - from as isize)
            }
        };
        if let Some(by) = by.filter(|by| *by != 0) {
            self.store.change(|saved| saved.move_group(group, by));
        }
    }

    pub(super) fn ask_to_delete_group(&mut self, name: WindowName, group: GroupId) {
        let saved = self.store.saved();
        let Some(record) = saved.group(group).filter(|_| !self.is_asking(name)) else {
            return;
        };
        if record.notes.is_empty() {
            self.delete_group(group);
            return;
        }
        let asked = Asked::DeleteGroup {
            name: record.name.clone(),
            threads: saved.listed_in(group),
        };
        let what = DialogKind::Together(Question::DeleteGroup(group));
        self.ask(name, what, |number| asked.dialog(number));
    }

    pub(super) fn delete_group(&mut self, group: GroupId) {
        self.regroup(|saved| saved.delete_group(group));
    }
}
