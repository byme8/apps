use gpui::{App, Context, Div, KeyBinding, Window, actions, prelude::*};

use super::model::SectionKey;
use super::name_dialog::Naming;
use super::{Opening, Sidebar, SidebarEvent, Spot};
use crate::thread::ThreadId;

pub const KEY_CONTEXT: &str = "HarnessSidebar";

actions!(
    harness_sidebar,
    [
        RowUp,
        RowDown,
        FirstRow,
        LastRow,
        Expand,
        Collapse,
        LookAtThread,
        EnterThread,
        RemoveThread,
        SettleThread,
        OpenRowMenu,
        RenameRow,
        CancelDrag,
    ]
);

pub fn bind_keys(cx: &mut App) {
    let context = Some(KEY_CONTEXT);
    cx.bind_keys([
        KeyBinding::new("up", RowUp, context),
        KeyBinding::new("down", RowDown, context),
        KeyBinding::new("home", FirstRow, context),
        KeyBinding::new("end", LastRow, context),
        KeyBinding::new("right", Expand, context),
        KeyBinding::new("left", Collapse, context),
        KeyBinding::new("space", LookAtThread, context),
        KeyBinding::new("enter", EnterThread, context),
        KeyBinding::new("delete", RemoveThread, context),
        KeyBinding::new("shift-f10", OpenRowMenu, context),
        KeyBinding::new("menu", OpenRowMenu, context),
        KeyBinding::new("f2", RenameRow, context),
        KeyBinding::new("escape", CancelDrag, context),
    ]);
    let search = Some(super::search::KEY_CONTEXT);
    cx.bind_keys([
        KeyBinding::new("up", RowUp, search),
        KeyBinding::new("down", RowDown, search),
    ]);
    if cfg!(target_os = "macos") {
        cx.bind_keys([
            KeyBinding::new("cmd-backspace", RemoveThread, context),
            KeyBinding::new("cmd-shift-s", SettleThread, context),
        ]);
    } else {
        cx.bind_keys([KeyBinding::new("ctrl-shift-s", SettleThread, context)]);
    }
}

impl Sidebar {
    pub(super) fn with_keys(&self, list: Div, cx: &mut Context<Self>) -> Div {
        list.key_context(KEY_CONTEXT)
            .track_focus(&self.focus)
            .tab_index(0)
            .on_action(cx.listener(|sidebar, _: &RowUp, _, cx| sidebar.step(-1, cx)))
            .on_action(cx.listener(|sidebar, _: &RowDown, _, cx| sidebar.step(1, cx)))
            .on_action(cx.listener(|sidebar, _: &FirstRow, _, cx| sidebar.go_to(0, cx)))
            .on_action(cx.listener(|sidebar, _: &LastRow, _, cx| {
                let last = sidebar.spots().len().saturating_sub(1);
                sidebar.go_to(last, cx);
            }))
            .on_action(cx.listener(Self::expand))
            .on_action(cx.listener(Self::collapse))
            .on_action(cx.listener(|sidebar, _: &LookAtThread, _, cx| {
                sidebar.press(Opening::Look, cx);
            }))
            .on_action(cx.listener(|sidebar, _: &EnterThread, _, cx| {
                sidebar.press(Opening::Enter, cx);
            }))
            .on_action(cx.listener(|sidebar, _: &RemoveThread, _, cx| {
                if let Some(Spot::Thread(id)) = sidebar.current() {
                    cx.emit(SidebarEvent::Remove(id));
                }
            }))
            .on_action(cx.listener(|sidebar, _: &SettleThread, _, cx| {
                if let Some(Spot::Thread(id)) = sidebar.current() {
                    sidebar.turn_aside(id, cx);
                }
            }))
            .on_action(cx.listener(|sidebar, _: &OpenRowMenu, window, cx| {
                if let Some(spot) = sidebar.current()
                    && let Some(at) = sidebar.below(&spot)
                {
                    sidebar.open_menu(spot, at, window, cx);
                }
            }))
            .on_action(cx.listener(Self::rename_row))
            .on_action(cx.listener(|sidebar, _: &CancelDrag, window, cx| {
                if cx.stop_active_drag(window) {
                    return;
                }
                if sidebar.shows_settled() || sidebar.is_searching(cx) {
                    sidebar.go_back(window, cx);
                } else {
                    cx.propagate();
                }
            }))
    }

    fn rename_row(&mut self, _: &RenameRow, window: &mut Window, cx: &mut Context<Self>) {
        let naming = match self.current() {
            Some(Spot::Thread(id)) => Naming::Thread(id),
            Some(Spot::Header(SectionKey::Group(id))) => Naming::Rename(id),
            Some(Spot::Header(SectionKey::Folder(_) | SectionKey::Settled)) | None => return,
        };
        self.ask_name(naming, window, cx);
    }

    fn go_to(&mut self, at: usize, cx: &mut Context<Self>) {
        if let Some(spot) = self.spots().into_iter().nth(at) {
            self.move_cursor(spot, cx);
        }
    }

    fn step(&mut self, by: isize, cx: &mut Context<Self>) {
        let spots = self.spots();
        let current = self.current();
        let at = spots.iter().position(|spot| Some(spot) == current.as_ref());
        let last = spots.len().saturating_sub(1);
        let next = at.map_or(0, |at| at.saturating_add_signed(by).min(last));
        self.go_to(next, cx);
    }

    pub fn neighbour(&self, open: Option<ThreadId>, by: isize) -> Option<ThreadId> {
        let shown = self.threads_shown();
        let count = shown.len() as isize;
        let open = open.map(Spot::Thread);
        let at = shown.iter().position(|spot| Some(spot) == open.as_ref());
        let from = match at {
            Some(at) => at as isize,
            None if by > 0 => -1,
            None => count,
        };
        let mut on_the_way = (1..=count).map(|step| (from + step * by).rem_euclid(count));
        on_the_way.find_map(|at| match shown.get(at as usize)? {
            Spot::Thread(id) => {
                let row = self.row(*id)?;
                row.unavailable.is_none().then_some(*id)
            }
            Spot::Header(_) => None,
        })
    }

    fn press(&mut self, by: Opening, cx: &mut Context<Self>) {
        match self.current() {
            Some(Spot::Header(key)) => self.toggle(key, cx),
            Some(Spot::Thread(id)) => self.open_thread(id, by, cx),
            None => {}
        }
    }

    fn header_of(&self, spot: &Spot) -> Option<(SectionKey, bool)> {
        let section = self.sections.iter().find(|section| match spot {
            Spot::Header(key) => section.key == *key,
            Spot::Thread(id) => section.rows.iter().any(|row| row.id == *id),
        })?;
        Some((section.key.clone(), section.collapsed))
    }

    fn expand(&mut self, _: &Expand, _: &mut Window, cx: &mut Context<Self>) {
        let Some(spot) = self.current() else {
            return;
        };
        match &spot {
            Spot::Header(key) => match self.header_of(&spot) {
                Some((_, true)) => self.toggle(key.clone(), cx),
                Some((_, false)) => self.step(1, cx),
                None => {}
            },
            Spot::Thread(id) => match self.row(*id) {
                Some(row) if row.is_folded() => self.fold(*id, false, cx),
                Some(row) if row.below > 0 => self.step(1, cx),
                _ => {}
            },
        }
    }

    fn collapse(&mut self, _: &Collapse, _: &mut Window, cx: &mut Context<Self>) {
        if self.shows_settled() {
            return;
        }
        let Some(spot) = self.current() else {
            return;
        };
        let Some((key, collapsed)) = self.header_of(&spot) else {
            return;
        };
        match spot {
            Spot::Thread(id) => {
                let row = self.row(id);
                if row.is_some_and(|row| row.below > 0 && !row.folded) {
                    self.fold(id, true, cx);
                } else {
                    let parent = self.parent_of(id).map(Spot::Thread);
                    self.move_cursor(parent.unwrap_or(Spot::Header(key)), cx);
                }
            }
            Spot::Header(_) if !collapsed => self.toggle(key, cx),
            Spot::Header(_) => {}
        }
    }
}
