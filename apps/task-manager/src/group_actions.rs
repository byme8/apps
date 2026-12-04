use gpui::{
    App, ClickEvent, Context, Div, FocusHandle, Stateful, Window, canvas, point, prelude::*, px,
};
use ui_kit_gpui::icons;
use ui_kit_gpui::table::{CELL_PAD_X, INDENT};
use ui_kit_gpui::theme::space;
use ui_kit_gpui::widgets::{button, labelled, tip};

use crate::groups::{self, GroupDef};
use crate::keys::{DeleteGroup, EditGroup, MoveGroupDown, MoveGroupUp, NewGroup, OpenMenu};
use crate::model::Row;
use crate::shell::Shell;

const MENU_TRIES: u8 = 3;

pub struct ConfirmDelete {
    pub id: u64,
    pub focus: FocusHandle,
    pub on_delete: bool,
    pub opened: Option<f64>,
}

impl Shell {
    pub fn new_group_button(&self, cx: &mut Context<Self>) -> Stateful<Div> {
        let enabled = !self.restarting;
        labelled(button("new-group", "New group...", enabled), "New group...")
            .occlude()
            .hoverable_tooltip(tip("New group  Ctrl+N"))
            .when(enabled, |b| {
                b.on_click(
                    cx.listener(|shell, _: &ClickEvent, window, cx| shell.new_group(window, cx)),
                )
            })
    }

    pub fn save_groups(&mut self) {
        self.settings.groups = self.model.defs();
        self.save();
    }

    pub fn new_group(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.open_group_dialog(None, GroupDef::default(), false, window, cx);
    }

    pub fn pin(&mut self, image: &str, window: &mut Window, cx: &mut Context<Self>) {
        self.open_group_dialog(None, groups::pin(image), true, window, cx);
    }

    pub fn edit_group(&mut self, id: u64, window: &mut Window, cx: &mut Context<Self>) {
        if let Some(g) = self.model.group(id) {
            let def = g.def.clone();
            self.open_group_dialog(Some(id), def, false, window, cx);
        }
    }

    pub fn move_group(&mut self, id: u64, delta: isize, cx: &mut Context<Self>) {
        if !self.restarting && self.model.move_group(id, delta) {
            self.save_groups();
            self.reveal_selection();
        }
        cx.notify();
    }

    pub fn ask_delete(&mut self, id: u64, window: &mut Window, cx: &mut Context<Self>) {
        if self.restarting {
            return;
        }
        self.menu = None;
        let focus = cx.focus_handle();
        window.focus(&focus, cx);
        self.confirm = Some(ConfirmDelete {
            id,
            focus,
            on_delete: false,
            opened: None,
        });
        cx.notify();
    }

    pub fn close_delete(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.confirm.take().is_some() {
            window.focus(&self.focus, cx);
            cx.notify();
        }
    }

    pub fn confirm_delete(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.restarting {
            return;
        }
        if let Some(c) = self.confirm.as_ref() {
            self.model.delete_group(c.id);
            self.save_groups();
            self.close_delete(window, cx);
            self.reveal_selection();
        }
    }

    pub fn on_new_group(&mut self, _: &NewGroup, window: &mut Window, cx: &mut Context<Self>) {
        if self.keys_live(window) {
            self.new_group(window, cx);
        }
    }

    fn selected_group_live(&self, window: &Window) -> Option<u64> {
        self.keys_live(window)
            .then(|| self.model.selected_group())
            .flatten()
    }

    pub fn on_edit_group(&mut self, _: &EditGroup, window: &mut Window, cx: &mut Context<Self>) {
        if let Some(id) = self.selected_group_live(window) {
            self.edit_group(id, window, cx);
        }
    }

    pub fn on_delete_group(
        &mut self,
        _: &DeleteGroup,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if let Some(id) = self.selected_group_live(window) {
            self.ask_delete(id, window, cx);
        }
    }

    pub fn on_move_up(&mut self, _: &MoveGroupUp, window: &mut Window, cx: &mut Context<Self>) {
        if let Some(id) = self.selected_group_live(window) {
            self.move_group(id, -1, cx);
        }
    }

    pub fn on_move_down(&mut self, _: &MoveGroupDown, window: &mut Window, cx: &mut Context<Self>) {
        if let Some(id) = self.selected_group_live(window) {
            self.move_group(id, 1, cx);
        }
    }

    pub fn on_open_menu(&mut self, _: &OpenMenu, window: &mut Window, cx: &mut Context<Self>) {
        let selected = self.model.selected_index();
        let Some(key) = selected.and_then(|i| self.model.key_at(i)) else {
            return;
        };
        if self.keys_live(window) {
            self.reveal_selection();
            self.pending_menu = Some((key, MENU_TRIES));
            cx.notify();
        }
    }

    pub fn menu_anchor(&self, cx: &mut Context<Self>) -> Option<impl IntoElement + use<>> {
        self.pending_menu?;
        let shell = cx.entity();
        let place = move |_, window: &mut Window, cx: &mut App| {
            shell.update(cx, |shell, cx| shell.place_pending_menu(window, cx))
        };
        Some(canvas(place, |_, _, _, _| {}).absolute())
    }

    fn place_pending_menu(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some((key, tries)) = self.pending_menu.take() else {
            return;
        };
        let Some(i) = self.model.index_of(key) else {
            return;
        };
        let view = self.list.viewport_bounds();
        let shown = self
            .list
            .bounds_for_item(i)
            .filter(|b| b.top() >= view.top() && b.bottom() <= view.bottom());
        let Some(bounds) = shown else {
            if tries > 1 {
                self.pending_menu = Some((key, tries - 1));
                self.list.scroll_to_reveal_item(i);
                cx.on_next_frame(window, |_, _, cx| cx.notify());
            }
            return;
        };
        let depth = match self.model.rows[i] {
            Row::Process { row, .. } => row.depth,
            _ => 0,
        };
        let x = space::ROW_INSET_X + CELL_PAD_X + depth as f32 * INDENT + icons::ICON_BOX;
        let at = point(bounds.left() + px(x), bounds.bottom());
        cx.defer_in(window, move |shell, window, cx| {
            shell.open_row_menu(key, at, window, cx)
        });
    }
}
