use super::Question;
use crate::desk::asking::DialogKind;
use crate::desk::starting::StartAt;
use crate::desk::windows::Next;
use crate::desk::{Desk, WindowName};
use crate::link::around::together;
use crate::link::threads::Dialog;
use crate::list::model::title_of;
use crate::store::record::{GroupId, Record};
use crate::store::tree::{Place, Tree};
use crate::thread::ThreadId;

impl From<together::Place> for Place {
    fn from(place: together::Place) -> Self {
        match place {
            together::Place::Under { thread } => Self::Under(ThreadId(thread)),
            together::Place::Group { group } => Self::Group(GroupId(group)),
            together::Place::Folder => Self::Folder,
        }
    }
}

impl Desk {
    pub(super) fn fold(&mut self, thread: ThreadId, is_folded: bool) {
        self.write_down(thread, |record| record.folded = is_folded);
    }

    pub(super) fn move_thread(&mut self, thread: ThreadId, place: Place) {
        self.refresh_list();
        let groups = &self.store.saved().groups;
        let standing = self.standing(thread);
        if standing.is_some_and(|standing| standing.takes(place, groups)) {
            self.regroup(|saved| {
                let _ = saved.place(thread, place);
            });
        }
    }

    pub(super) fn ask_parent(&mut self, name: WindowName, thread: ThreadId) {
        self.refresh_list();
        let standing = self.standing(thread);
        let offered = standing.map_or_else(Vec::new, |standing| standing.parents());
        if !offered.is_empty() {
            let what = DialogKind::Together(Question::Parent(thread));
            self.ask(name, what, |number| Dialog::Parents { number, offered });
        }
    }

    pub(super) fn chosen(&mut self, name: WindowName, number: u32, parent: ThreadId) {
        let Some(asking) = self.answered(name, number) else {
            return;
        };
        match asking.what {
            DialogKind::Together(Question::Parent(thread)) => {
                self.move_thread(thread, Place::Under(parent));
            }
            _ => self.put_back(name, asking),
        }
    }

    pub(in crate::desk) fn put_draft(&mut self, draft: ThreadId, place: &together::Place) {
        let place = place.clone().into();
        self.regroup(|saved| {
            let _ = saved.place(draft, place);
        });
        self.show_section_of(draft);
        self.unfold_above(draft);
    }

    fn show_section_of(&mut self, thread: ThreadId) {
        self.store.change(|saved| {
            let trees = saved.listed_trees();
            let holds = |tree: &&Tree| tree.branches.iter().any(|b| b.record.id == thread);
            let Some(root) = trees.iter().find(holds).map(Tree::root) else {
                return;
            };
            let folder = root.folder.clone();
            match saved.group_of(root.id).map(|group| group.id) {
                Some(id) => {
                    let mut groups = saved.groups.iter_mut();
                    if let Some(group) = groups.find(|group| group.id == id) {
                        group.collapsed = false;
                    }
                }
                None => saved.collapsed_folders.retain(|shut| *shut != folder),
            }
        });
    }

    fn can_start(&self, name: WindowName) -> bool {
        !self.is_asking(name) && self.store.is_listed()
    }

    pub(super) fn start_under(&mut self, name: WindowName, parent: ThreadId) {
        let record = self.store.thread(parent);
        let record = record.filter(|record| record.started && !record.is_main);
        let Some(record) = record.filter(|_| self.can_start(name)) else {
            return;
        };
        let folder = record.folder.clone();
        if record.folded {
            self.fold(parent, false);
        }
        let place = together::Place::Under { thread: parent.0 };
        self.flush(name, Next::Draft(StartAt { folder, place }));
    }

    pub(super) fn start_in_group(&mut self, name: WindowName, group: GroupId) {
        let saved = self.store.saved();
        if saved.group(group).is_none() || !self.can_start(name) {
            return;
        }
        let open = self.open_in(name).and_then(|open| self.store.thread(open));
        let open = || Some(open.filter(|record| !record.is_main)?.folder.clone());
        let filtered = saved.filtered_folders();
        let known = saved.known_folders();
        let offered = if filtered.is_empty() { known } else { filtered };
        let first = || offered.first().map(|folder| folder.to_path_buf());
        let only = || first().filter(|_| offered.len() == 1);
        let folder = saved.folder_of_group(group);
        match folder.or_else(only).or_else(open).or_else(first) {
            Some(folder) => {
                let place = together::Place::Group { group: group.0 };
                self.flush(name, Next::Draft(StartAt { folder, place }));
            }
            None => {
                self.choose_folder(name);
                if let Some(window) = self.window_mut(name) {
                    window.together.waits_for_folder = Some(group);
                }
            }
        }
    }

    pub(in crate::desk) fn awaited_place(&mut self, name: WindowName) -> together::Place {
        let window = self.window_mut(name);
        let group = window.and_then(|window| window.together.waits_for_folder.take());
        group.map_or(together::Place::Folder, |group| together::Place::Group {
            group: group.0,
        })
    }

    pub(in crate::desk) fn place_of(&self, record: &Record) -> Option<String> {
        if record.started {
            return None;
        }
        let parent = record.parent.and_then(|parent| self.store.thread(parent));
        let under = parent.map(|parent| format!("Under \u{201C}{}\u{201D}", title_of(parent)));
        let group = record.group.and_then(|id| self.store.saved().group(id));
        under.or_else(|| group.map(|group| format!("In \u{201C}{}\u{201D}", group.name)))
    }
}
