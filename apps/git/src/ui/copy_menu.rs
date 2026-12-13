use std::path::{Path, PathBuf};

use gpui::{
    ClipboardItem, Context, Div, MouseButton, MouseDownEvent, Pixels, Point, SharedString,
    Stateful, Window, point, prelude::*, px,
};
use ui_kit_gpui::menu::MenuItem;
use ui_kit_gpui::table::CELL_PAD_X;

use super::branches::Leaf;
use super::path_tree::leaf_name;
use super::shell::Shell;

fn native(path: &Path) -> PathBuf {
    path.components().collect()
}

pub fn copy_item(label: impl Into<SharedString>, text: String) -> MenuItem {
    MenuItem::action(label, true, move |_, cx| {
        cx.write_to_clipboard(ClipboardItem::new_string(text.clone()))
    })
}

pub fn copy_ref_item(leaf: &Leaf) -> MenuItem {
    let tag = leaf.rev.starts_with("refs/tags/");
    let label = if tag {
        "Copy Tag Name"
    } else {
        "Copy Branch Name"
    };
    copy_item(label, leaf.name.clone())
}

impl Shell {
    pub fn absolute_path(&self, relative: &str) -> Option<PathBuf> {
        let parts = relative.split('/').filter(|part| !part.is_empty());
        let root = native(self.repo.as_ref()?);
        Some(parts.fold(root, |acc, part| acc.join(part)))
    }

    pub fn copy_path_items(&self, path: &str) -> Vec<MenuItem> {
        let folder = !self.recorded_path(path);
        let relative = path.trim_end_matches('/');
        let Some(absolute) = self.absolute_path(relative) else {
            return Vec::new();
        };
        let name = if folder {
            "Copy Folder Name"
        } else {
            "Copy File Name"
        };
        let mut items = vec![
            copy_item(name, leaf_name(relative).to_string()),
            copy_item("Copy Path", absolute.display().to_string()),
            copy_item("Copy Relative Path", relative.to_string()),
        ];
        if let Some(parent) = absolute.parent().filter(|_| !folder) {
            items.push(copy_item("Copy Folder Path", parent.display().to_string()));
        }
        items
    }

    pub fn open_repo_menu(
        &mut self,
        path: &Path,
        at: Point<Pixels>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let Some(ws) = self.workspace.as_ref() else {
            return;
        };
        if !ws.find(path).is_some_and(|r| r.opens()) {
            return;
        }
        let mut items = Vec::new();
        if let Some(name) = path.file_name() {
            let name = name.to_string_lossy().into_owned();
            items.push(copy_item("Copy Folder Name", name));
        }
        items.push(copy_item("Copy Path", native(path).display().to_string()));
        let status = ws.status.get(path);
        if let Some(branch) = status.and_then(|s| s.branch.clone()) {
            items.push(copy_item("Copy Branch Name", branch));
        }
        self.show_menu(at, items, window, cx);
    }

    pub fn repo_menu_at_focus(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(ws) = self.workspace.as_ref().filter(|_| self.list_shown()) else {
            return;
        };
        let Some((i, path)) = ws.focused_row().zip(ws.focus.clone()) else {
            return;
        };
        let at = ws.list.bounds_for_item(i).map_or_else(
            || window.mouse_position(),
            |b| b.bottom_left() + point(px(CELL_PAD_X), px(0.)),
        );
        self.open_repo_menu(&path, at, window, cx);
    }
}

pub fn on_repo_press(row: Stateful<Div>, path: PathBuf, cx: &mut Context<Shell>) -> Stateful<Div> {
    let press = cx.listener(move |shell: &mut Shell, e: &MouseDownEvent, window, cx| {
        window.prevent_default();
        if let Some(ws) = shell.workspace.as_mut() {
            ws.focus = Some(path.clone());
        }
        cx.notify();
        shell.open_repo_menu(&path, e.position, window, cx);
    });
    row.on_mouse_down(MouseButton::Right, press)
}
