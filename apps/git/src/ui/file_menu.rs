use gpui::{
    AppContext, Context, DismissEvent, Div, ListState, MouseButton, MouseDownEvent, Pixels, Point,
    Stateful, Window, point, prelude::*, px,
};
use ui_kit_gpui::menu::{ContextMenu, MenuItem};
use ui_kit_gpui::table::CELL_PAD_X;

use super::changes::{ChangeRow, LeftMode};
use super::changes_tree::dir_path;
use super::shell::Shell;

impl Shell {
    pub fn show_menu(
        &mut self,
        at: Point<Pixels>,
        items: Vec<MenuItem>,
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

    pub fn recorded_path(&self, path: &str) -> bool {
        let on_disk = self.repo.as_ref().map(|r| r.join(path));
        !path.ends_with('/') && !on_disk.is_some_and(|p| p.is_dir())
    }

    pub fn history_item(&self, path: String, cx: &mut Context<Self>) -> MenuItem {
        let this = cx.entity().downgrade();
        MenuItem::action("Show history", true, move |window, cx| {
            let _ = this.update(cx, |s, cx| s.show_file_history(path.clone(), window, cx));
        })
    }

    pub fn open_file_menu(
        &mut self,
        path: String,
        at: Point<Pixels>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let copies = self.copy_path_items(&path);
        let mut items = Vec::new();
        let (new, delete) = if self.changes.mode == LeftMode::Files {
            let (new, delete) = self.files_menu_items(&path, cx);
            (new, Some(delete))
        } else {
            (Vec::new(), None)
        };
        if !new.is_empty() {
            items.extend(new);
            items.push(MenuItem::separator());
        }
        if self.recorded_path(&path) && !self.plain_folder() {
            items.push(self.history_item(path, cx));
            items.push(MenuItem::separator());
        }
        items.extend(copies);
        if let Some(delete) = delete {
            items.push(MenuItem::separator());
            items.push(delete);
        }
        self.show_menu(at, items, window, cx);
    }

    pub fn file_menu_at_selection(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let below = |list: &ListState, i: usize, window: &Window| {
            list.bounds_for_item(i).map_or_else(
                || window.mouse_position(),
                |b| b.bottom_left() + point(px(CELL_PAD_X), px(0.)),
            )
        };
        let (focus, list, row) = match self.changes.mode {
            LeftMode::History => {
                if let Some(i) = self.history_at()
                    && self.history.focus.is_focused(window)
                {
                    let at = below(&self.history.list, i, window);
                    let key = self.history.rows[i].key();
                    self.open_history_menu(&key, at, window, cx);
                }
                return;
            }
            LeftMode::Changes => {
                let key = self.changes.sel.as_ref();
                let at = key.and_then(|k| self.changes.row_of(k));
                let path = at.and_then(|i| match &self.changes.rows[i] {
                    ChangeRow::File(_, e, _) => Some((i, e.path.clone())),
                    ChangeRow::Folder { key, .. } => Some((i, dir_path(key).to_string())),
                    ChangeRow::Header(..) => None,
                });
                (&self.changes.focus, &self.changes.list, path)
            }
            LeftMode::Files => {
                let sel = self.files.sel.as_deref();
                let at = sel.and_then(|s| self.files.row_of(s));
                let path = at.map(|i| (i, self.files.rows[i].entry.rel.clone()));
                (&self.files.focus, &self.files.list, path)
            }
            LeftMode::Branches | LeftMode::Repos => return,
        };
        let Some((i, path)) = row.filter(|_| focus.is_focused(window)) else {
            return;
        };
        let at = below(list, i, window);
        self.open_file_menu(path, at, window, cx);
    }
}

pub fn on_right_press(
    row: Stateful<Div>,
    path: String,
    cx: &mut Context<Shell>,
    select: impl Fn(&mut Shell, &mut Window, &mut Context<Shell>) + 'static,
) -> Stateful<Div> {
    let press = cx.listener(move |shell: &mut Shell, e: &MouseDownEvent, window, cx| {
        window.prevent_default();
        select(shell, window, cx);
        cx.notify();
        shell.open_file_menu(path.clone(), e.position, window, cx);
    });
    row.on_mouse_down(MouseButton::Right, press)
}
