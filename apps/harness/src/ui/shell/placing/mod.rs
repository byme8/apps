use gpui::{Context, Window};

use super::Shell;
use crate::store::tree::{Place, Tree};
use crate::thread::ThreadId;

impl Shell {
    pub(super) fn place(&mut self, thread: ThreadId, place: Place, cx: &mut Context<Self>) {
        self.regroup(cx, |saved| {
            let _ = saved.place(thread, place);
        });
    }

    pub(super) fn show_section_of(&mut self, thread: ThreadId, cx: &mut Context<Self>) {
        self.store.change(cx, |saved| {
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

    pub(super) fn start_under(
        &mut self,
        parent: ThreadId,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let Some(record) = self.store.thread(parent) else {
            return;
        };
        let folder = record.folder.clone();
        if record.folded {
            self.store.edit(cx, parent, |record| record.folded = false);
        }
        self.start_at(&folder, Place::Under(parent), window, cx);
    }
}
