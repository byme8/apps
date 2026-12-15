use gpui::{Context, DismissEvent, Entity, Pixels, Point, Window, prelude::*};
use ui_kit_gpui::menu::{ContextMenu, MenuItem};

use crate::command_dialog::{self, CommandHost, DialogSlot};
use crate::commands::{Command, Store};
use crate::launcher::{Entry, Launcher};

impl CommandHost for Launcher {
    fn slot(&mut self) -> &mut DialogSlot {
        &mut self.form
    }

    fn store(&self) -> &Entity<Store> {
        &self.store
    }

    fn clock(&self) -> f64 {
        Launcher::clock(self)
    }

    fn dialog_saved(&mut self, result: Result<(), String>, _: &mut Window, cx: &mut Context<Self>) {
        self.note = result.err().map(|e| format!("Not saved: {e}").into());
        self.search.update(cx, |f, cx| f.set_text("", cx));
        self.refresh(false, cx);
    }

    fn dialog_closed(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.search.update(cx, |f, cx| f.focus(window, cx));
    }
}

impl Launcher {
    pub fn open_dialog(
        &mut self,
        editing: Option<Command>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.menu = None;
        command_dialog::open(self, editing, window, cx);
    }

    pub fn open_row_menu(
        &mut self,
        index: usize,
        at: Point<Pixels>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if self.form.is_open() {
            return;
        }
        let Some(Entry::Item { item, user: true }) = self.results.get(index) else {
            return;
        };
        let command = Command {
            name: item.name.clone(),
            target: item.target.clone(),
        };
        self.selected = index;
        self.move_highlight(false);
        let edit = cx.entity().downgrade();
        let delete = edit.clone();
        let for_edit = command.clone();
        let items = vec![
            MenuItem::action("Edit...", true, move |window, cx| {
                edit.update(cx, |l, cx| {
                    l.open_dialog(Some(for_edit.clone()), window, cx)
                })
                .ok();
            }),
            MenuItem::action("Delete", true, move |_, cx| {
                delete
                    .update(cx, |l, cx| l.delete_command(&command, cx))
                    .ok();
            }),
        ];
        let menu = cx.new(|cx| ContextMenu::new(at, items, window, cx));
        let subscription = cx.subscribe(&menu, |l, _, _: &DismissEvent, cx| {
            l.menu = None;
            cx.notify();
        });
        self.menu = Some((menu, subscription));
        cx.notify();
    }

    fn delete_command(&mut self, key: &Command, cx: &mut Context<Self>) {
        if let Some(result) = command_dialog::delete_command(&self.store, key, cx) {
            self.note = result.err().map(|e| format!("Not saved: {e}").into());
            self.refresh(true, cx);
        }
        cx.notify();
    }
}
