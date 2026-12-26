use gpui::{AnyElement, Context, Entity, SharedString, Subscription, Window, prelude::*};

use super::model::SectionKey;
use super::name_dialog::{NameDialog, NameDialogEvent, Naming};
use super::{Sidebar, SidebarEvent, Spot};
use crate::store::record::GroupId;
use crate::thread::ThreadId;

pub(super) struct Asking {
    pub(super) dialog: Entity<NameDialog>,
    naming: Naming,
    _events: Subscription,
}

impl Sidebar {
    pub fn name_dialog(&self) -> Option<AnyElement> {
        let asking = self.asking.as_ref()?;
        Some(asking.dialog.clone().into_any_element())
    }

    pub fn is_occupied(&self) -> bool {
        self.asking.is_some() || self.menu.is_some()
    }

    pub fn ask_thread_name(&mut self, id: ThreadId, window: &mut Window, cx: &mut Context<Self>) {
        self.ask_name(Naming::Thread(id), window, cx);
    }

    fn present_name(&self, naming: Naming) -> Option<SharedString> {
        match naming {
            Naming::New(_) => Some(SharedString::default()),
            Naming::Rename(id) => {
                let group = self.groups.iter().find(|group| group.id == id)?;
                Some(group.name.clone())
            }
            Naming::Thread(id) => Some(self.known_row(id)?.title.clone()),
        }
    }

    pub(super) fn ask_name(&mut self, naming: Naming, window: &mut Window, cx: &mut Context<Self>) {
        let Some(name) = self.present_name(naming) else {
            return;
        };
        let is_own = |id: GroupId| matches!(naming, Naming::Rename(own) if own == id);
        let others = self.groups.iter().filter(|group| !is_own(group.id));
        let others = others.map(|group| group.name.clone()).collect();
        let dialog = cx.new(|cx| NameDialog::new(naming, name, others, window, cx));
        let events = cx.subscribe_in(&dialog, window, Self::name_given);
        self.asking = Some(Asking {
            dialog,
            naming,
            _events: events,
        });
        cx.notify();
    }

    pub fn show_group(&mut self, group: GroupId, cx: &mut Context<Self>) {
        if self.is_searching(cx) {
            self.clear_search(cx);
        }
        self.move_cursor(Spot::Header(SectionKey::Group(group)), cx);
    }

    fn name_given(
        &mut self,
        dialog: &Entity<NameDialog>,
        event: &NameDialogEvent,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let Some(asking) = self.asking.take() else {
            return;
        };
        let goes_to_group = matches!(
            (asking.naming, event),
            (Naming::New(None), NameDialogEvent::Named(_))
        );
        if goes_to_group || dialog.read(cx).has_keys(window, cx) {
            window.focus(&self.focus, cx);
        }
        cx.notify();
        let NameDialogEvent::Named(name) = event else {
            return;
        };
        let name = name.clone();
        let event = match asking.naming {
            Naming::New(Some(thread)) => SidebarEvent::MoveToNew(thread, name),
            Naming::New(None) => SidebarEvent::NewGroup(name),
            Naming::Rename(group) => SidebarEvent::Rename(group, name),
            Naming::Thread(thread) => SidebarEvent::RenameThread(thread, name),
        };
        self.send(event, cx);
    }
}
