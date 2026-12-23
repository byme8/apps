use gpui::{AnyElement, Context, Entity, SharedString, Subscription, Window, prelude::*};

use super::name_dialog::{NameDialog, NameDialogEvent, Naming};
use super::{Sidebar, SidebarEvent};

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

    pub(super) fn ask_name(&mut self, naming: Naming, window: &mut Window, cx: &mut Context<Self>) {
        let mut name = SharedString::default();
        let mut others = Vec::new();
        for group in &self.groups {
            match naming {
                Naming::Rename(id) if id == group.id => name = group.name.clone(),
                _ => others.push(group.name.clone()),
            }
        }
        let dialog = cx.new(|cx| NameDialog::new(naming, name, others, window, cx));
        let events = cx.subscribe_in(&dialog, window, Self::name_given);
        self.asking = Some(Asking {
            dialog,
            naming,
            _events: events,
        });
        cx.notify();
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
        if dialog.read(cx).has_keys(window, cx) {
            window.focus(&self.focus, cx);
        }
        cx.notify();
        let NameDialogEvent::Named(name) = event else {
            return;
        };
        let name = name.clone();
        let event = match asking.naming {
            Naming::New(thread) => SidebarEvent::MoveToNew(thread, name),
            Naming::Rename(group) => SidebarEvent::Rename(group, name),
        };
        self.send(event, cx);
    }
}
