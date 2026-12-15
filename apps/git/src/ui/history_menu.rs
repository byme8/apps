use gpui::{
    Context, Div, MouseButton, MouseDownEvent, Pixels, Point, Stateful, Window, prelude::*,
};
use ui_kit_gpui::menu::MenuItem;

use super::history_rows::{HistoryRow, RowKey};
use super::shell::Shell;
use crate::git::history_restore::Target;

impl Shell {
    fn restore_item(
        &self,
        label: &'static str,
        target: Target,
        cx: &mut Context<Self>,
    ) -> MenuItem {
        let refused = self.restore_plan(&target).err();
        let this = cx.entity().downgrade();
        let item = MenuItem::action(label, refused.is_none(), move |window, cx| {
            let _ = this.update(cx, |s, cx| s.ask_restore(target.clone(), window, cx));
        });
        match refused {
            Some(reason) => item.tooltip(reason),
            None => item,
        }
    }

    fn history_items(&self, row: &HistoryRow, cx: &mut Context<Self>) -> Vec<MenuItem> {
        let everything = "Restore everything to this step...";
        match row {
            HistoryRow::Day(_) => Vec::new(),
            HistoryRow::Step { id, .. } => {
                vec![self.restore_item(everything, Target::Step(*id), cx)]
            }
            HistoryRow::Start(_) => {
                let steps = self.open_history().map(|h| &h.steps);
                let first = steps.and_then(|s| s.first()).map(|s| s.id);
                vec![self.restore_item(everything, Target::Start(first), cx)]
            }
            HistoryRow::File { step, path, .. } | HistoryRow::Version { step, path, .. } => {
                let target = |before| Target::File {
                    step: *step,
                    path: path.clone(),
                    before,
                };
                let mut items = Vec::new();
                if self.history.filter.is_none() {
                    items.push(self.history_item(path.clone(), cx));
                    items.push(MenuItem::separator());
                }
                let before = "Restore the version before this step...";
                items.push(self.restore_item("Restore this version...", target(false), cx));
                items.push(self.restore_item(before, target(true), cx));
                items.push(MenuItem::separator());
                items.extend(self.copy_path_items(path));
                items
            }
        }
    }

    pub fn open_history_menu(
        &mut self,
        key: &RowKey,
        at: Point<Pixels>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let row = self.history.rows.iter().find(|r| r.key() == *key).cloned();
        let items = row.map_or_else(Vec::new, |row| self.history_items(&row, cx));
        if !items.is_empty() {
            self.show_menu(at, items, window, cx);
        }
    }
}

pub fn on_history_press(row: Stateful<Div>, key: RowKey, cx: &mut Context<Shell>) -> Stateful<Div> {
    let press = cx.listener(move |shell: &mut Shell, e: &MouseDownEvent, window, cx| {
        window.prevent_default();
        window.focus(&shell.history.focus, cx);
        shell.history.sel = Some(key.clone());
        cx.notify();
        shell.open_history_menu(&key, e.position, window, cx);
    });
    row.on_mouse_down(MouseButton::Right, press)
}
