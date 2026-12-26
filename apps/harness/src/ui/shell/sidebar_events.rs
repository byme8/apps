use gpui::{App, ClipboardItem, Context, Entity, Window};

use super::Shell;
use super::starting::Target;
use crate::store::record::Saved;
use crate::store::tree::Place;
use crate::thread::ThreadId;
use crate::ui::sidebar::model::SectionKey;
use crate::ui::sidebar::{Opening, Sidebar, SidebarEvent};

impl Shell {
    pub(super) fn sidebar_event(
        &mut self,
        _: &Entity<Sidebar>,
        event: &SidebarEvent,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        match event {
            SidebarEvent::NewThread => self.ask_for_thread(Place::Folder, window, cx),
            SidebarEvent::NewThreadIn(folder) => self.start_in(folder, window, cx),
            SidebarEvent::NewThreadInGroup(group) => self.start_in_group(*group, window, cx),
            SidebarEvent::NewGroup(name) => self.add_group(name, cx),
            SidebarEvent::AddFolder => {
                Self::choose_folder(Target::New(Place::Folder), window, cx);
            }
            SidebarEvent::RemoveFolder(folder) => {
                self.regroup(cx, |saved| saved.remove_folder(folder));
                self.leave_empty_sidebar(window, cx);
            }
            SidebarEvent::ShowFolders(folders) => {
                self.regroup(cx, |saved| saved.folder_filter.clone_from(folders));
            }
            SidebarEvent::LeaveSearch => {
                self.close_threads(window, cx);
                self.focus_message(window, cx);
            }
            SidebarEvent::NothingListed => self.focus_in_threads(window, cx),
            SidebarEvent::Open { thread, by } => match by {
                Opening::Look => self.open(*thread, window, cx),
                Opening::Click => {
                    self.open(*thread, window, cx);
                    self.close_threads_by_click(window, cx);
                }
                Opening::Enter => self.open_asked(*thread, window, cx),
            },
            SidebarEvent::Toggle(key) => self.toggle(key, cx),
            SidebarEvent::Fold(thread, folded) => {
                self.store
                    .edit(cx, *thread, |record| record.folded = *folded);
                self.refresh(cx);
            }
            SidebarEvent::CopySession(thread) => {
                let record = self.store.thread(*thread);
                if let Some(session) = record.and_then(|record| record.session.clone()) {
                    cx.write_to_clipboard(ClipboardItem::new_string(session));
                }
            }
            SidebarEvent::Settle(thread) => self.ask_to_settle(*thread, window, cx),
            SidebarEvent::BringBack(thread) => self.bring_back(*thread, cx),
            SidebarEvent::Remove(thread) => self.ask_to_remove(*thread, window, cx),
            SidebarEvent::NewThreadUnder(thread) => self.start_under(*thread, window, cx),
            SidebarEvent::AskParent(thread) => self.pick_parent(*thread, window, cx),
            SidebarEvent::MoveTo(thread, place) => self.place(*thread, *place, cx),
            SidebarEvent::MoveToNew(thread, name) => self.regroup(cx, |saved| {
                if let Ok(name) = saved.check_name(name, None) {
                    let group = saved.add_group(name);
                    saved.move_thread(*thread, Some(group));
                }
            }),
            SidebarEvent::RenameThread(thread, name) => {
                self.store.edit(cx, *thread, |record| {
                    record.title = Some(name.clone());
                    record.has_given_title = true;
                });
                self.refresh(cx);
            }
            SidebarEvent::Rename(group, name) => self.regroup(cx, |saved| {
                if let Ok(name) = saved.check_name(name, Some(*group)) {
                    saved.rename_group(*group, name);
                }
            }),
            SidebarEvent::MoveGroup(group, by) => {
                self.regroup(cx, |saved| saved.move_group(*group, *by));
            }
            SidebarEvent::Notes(group) => self.open_notes(*group, window, cx),
            SidebarEvent::Delete(group) => self.ask_to_delete_group(*group, window, cx),
        }
    }

    pub(super) fn regroup<R>(
        &mut self,
        cx: &mut Context<Self>,
        change: impl FnOnce(&mut Saved) -> R,
    ) -> R {
        let result = self.store.change(cx, change);
        self.refresh(cx);
        result
    }

    fn add_group(&mut self, name: &str, cx: &mut Context<Self>) {
        let added = self.regroup(cx, |saved| {
            let name = saved.check_name(name, None).ok()?;
            Some(saved.add_group(name))
        });
        if let Some(group) = added {
            self.sidebar
                .update(cx, |sidebar, cx| sidebar.show_group(group, cx));
        }
    }

    pub(super) fn unfold_above(&mut self, thread: ThreadId, cx: &mut Context<Self>) {
        if self.store.thread(thread).is_some_and(|r| r.is_settled()) {
            return;
        }
        let folded = self.store.saved().folded_above(thread);
        for above in &folded {
            self.store.edit(cx, *above, |record| record.folded = false);
        }
        if !folded.is_empty() {
            self.refresh(cx);
        }
    }

    pub(super) fn is_sidebar_empty(&self, cx: &App) -> bool {
        let saved = self.store.saved();
        let has_threads = saved.threads.iter().any(|record| !record.aside);
        let has_sections = !saved.groups.is_empty() || !saved.folders.is_empty();
        !has_threads && !has_sections && !self.sidebar.read(cx).shows_settled()
    }

    pub(super) fn leave_empty_sidebar(&self, window: &mut Window, cx: &mut Context<Self>) {
        if self.is_sidebar_empty(cx) {
            self.focus_in_threads(window, cx);
        }
    }

    fn toggle(&mut self, key: &SectionKey, cx: &mut Context<Self>) {
        self.store.change(cx, |saved| match key {
            SectionKey::Group(id) => {
                if let Some(group) = saved.groups.iter_mut().find(|group| group.id == *id) {
                    group.collapsed = !group.collapsed;
                }
            }
            SectionKey::Folder(folder) => {
                let collapsed = &mut saved.collapsed_folders;
                match collapsed.iter().position(|shut| shut == folder) {
                    Some(at) => {
                        collapsed.remove(at);
                    }
                    None => collapsed.push(folder.clone()),
                }
            }
            SectionKey::Settled => {}
        });
        self.refresh(cx);
    }
}
