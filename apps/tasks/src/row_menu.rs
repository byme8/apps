use gpui::{Context, DismissEvent, Pixels, Point, Window, prelude::*};
use ui_kit_gpui::menu::{ContextMenu, MenuItem};

use crate::end_actions::EndKind;
use crate::model::{RowKey, Section};
use crate::shell::Shell;

type Run = Box<dyn Fn(&mut Shell, &mut Window, &mut Context<Shell>)>;

impl Shell {
    pub fn open_row_menu(
        &mut self,
        key: RowKey,
        at: Point<Pixels>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let this = cx.entity().downgrade();
        let item = |label: &'static str, enabled: bool, run: Run| {
            let this = this.clone();
            MenuItem::action(label, enabled, move |window, cx| {
                let _ = this.update(cx, |shell, cx| run(shell, window, cx));
            })
        };
        let end = |kind: EndKind| -> Run { Box::new(move |s, w, cx| s.ask_end(key, kind, w, cx)) };
        let open = !self.restarting;
        let items = match key {
            RowKey::Process(_, id) => {
                let Some(p) = self.model.process(id) else {
                    return;
                };
                let image = p.name.clone();
                let has_path = !p.exe.is_empty();
                vec![
                    item("End task...", true, end(EndKind::Task)).shortcut("Del"),
                    item("End process tree...", true, end(EndKind::Tree)).shortcut("Shift+Del"),
                    MenuItem::separator(),
                    item(
                        "Open file location",
                        has_path,
                        Box::new(move |s, _, cx| s.open_location(id, cx)),
                    )
                    .shortcut("Enter"),
                    MenuItem::separator(),
                    item(
                        "Pin as group...",
                        open,
                        Box::new(move |s, w, cx| s.pin(&image, w, cx)),
                    ),
                ]
            }
            RowKey::Header(Section::All) => {
                vec![
                    item(
                        "New group...",
                        open,
                        Box::new(|s, w, cx| s.new_group(w, cx)),
                    )
                    .shortcut("Ctrl+N"),
                ]
            }
            RowKey::Header(Section::Group(id)) => {
                let i = self
                    .model
                    .groups
                    .iter()
                    .position(|g| g.id == id)
                    .unwrap_or(0);
                let last = self.model.groups.len().saturating_sub(1);
                let members = self.model.members.get(i).map_or(0, |m| m.count);
                vec![
                    item("End group...", members > 0, end(EndKind::Group)).shortcut("Del"),
                    MenuItem::separator(),
                    item(
                        "Edit group...",
                        open,
                        Box::new(move |s, w, cx| s.edit_group(id, w, cx)),
                    )
                    .shortcut("F2"),
                    item(
                        "Move up",
                        open && i > 0,
                        Box::new(move |s, _, cx| s.move_group(id, -1, cx)),
                    )
                    .shortcut("Alt+Up"),
                    item(
                        "Move down",
                        open && i < last,
                        Box::new(move |s, _, cx| s.move_group(id, 1, cx)),
                    )
                    .shortcut("Alt+Down"),
                    MenuItem::separator(),
                    item(
                        "Delete group...",
                        open,
                        Box::new(move |s, w, cx| s.ask_delete(id, w, cx)),
                    )
                    .shortcut("Ctrl+Del"),
                ]
            }
        };
        self.show_menu(items, at, window, cx);
    }

    pub fn show_menu(
        &mut self,
        items: Vec<MenuItem>,
        at: Point<Pixels>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let menu = cx.new(|cx| ContextMenu::new(at, items, window, cx));
        let subscription = cx.subscribe(&menu, |shell, _, _: &DismissEvent, cx| {
            shell.menu = None;
            cx.notify();
        });
        self.menu = Some((menu, subscription));
        cx.notify();
    }
}
