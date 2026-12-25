use gpui::{ClipboardItem, Context, Entity, Window};

use super::Shell;
use super::starting::Target;
use crate::store::record::Saved;
use crate::ui::sidebar::model::SectionKey;
use crate::ui::sidebar::{Sidebar, SidebarEvent};

impl Shell {
    pub(super) fn sidebar_event(
        &mut self,
        _: &Entity<Sidebar>,
        event: &SidebarEvent,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        match event {
            SidebarEvent::NewThread => self.ask_for_thread(window, cx),
            SidebarEvent::NewThreadIn(folder) => self.start_in(folder, window, cx),
            SidebarEvent::AddFolder => Self::choose_folder(Target::New, window, cx),
            SidebarEvent::RemoveFolder(folder) => {
                self.regroup(cx, |saved| saved.remove_folder(folder));
                self.leave_empty_sidebar(window, cx);
            }
            SidebarEvent::ShowFolders(folders) => {
                self.regroup(cx, |saved| saved.folder_filter.clone_from(folders));
            }
            SidebarEvent::LeaveSearch => self.focus_message(window, cx),
            SidebarEvent::Preview(thread) => self.show_in_tab(*thread, true, cx),
            SidebarEvent::Keep(thread) => {
                self.show_in_tab(*thread, false, cx);
                self.focus_message_soon(window, cx);
            }
            SidebarEvent::Toggle(key) => self.toggle(key, cx),
            SidebarEvent::CopySession(thread) => {
                let record = self.store.thread(*thread);
                if let Some(session) = record.and_then(|record| record.session.clone()) {
                    cx.write_to_clipboard(ClipboardItem::new_string(session));
                }
            }
            SidebarEvent::Remove(thread) => self.ask_to_remove(*thread, window, cx),
            SidebarEvent::MoveTo(thread, group) => {
                self.regroup(cx, |saved| saved.move_thread(*thread, *group));
            }
            SidebarEvent::MoveToNew(thread, name) => self.regroup(cx, |saved| {
                if let Ok(name) = saved.check_name(name, None) {
                    let group = saved.add_group(name);
                    saved.move_thread(*thread, Some(group));
                }
            }),
            SidebarEvent::Rename(group, name) => self.regroup(cx, |saved| {
                if let Ok(name) = saved.check_name(name, Some(*group)) {
                    saved.rename_group(*group, name);
                }
            }),
            SidebarEvent::MoveGroup(group, by) => {
                self.regroup(cx, |saved| saved.move_group(*group, *by));
            }
            SidebarEvent::Delete(group) => {
                self.regroup(cx, |saved| saved.delete_group(*group));
                self.leave_empty_sidebar(window, cx);
            }
        }
    }

    pub(super) fn regroup(&mut self, cx: &mut Context<Self>, change: impl FnOnce(&mut Saved)) {
        self.store.change(cx, change);
        self.refresh(cx);
    }

    fn leave_empty_sidebar(&self, window: &mut Window, cx: &mut Context<Self>) {
        let saved = self.store.saved();
        let has_threads = saved.threads.iter().any(|record| record.started);
        if saved.groups.is_empty() && saved.folders.is_empty() && !has_threads {
            self.focus_message(window, cx);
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
        });
        self.refresh(cx);
    }
}
