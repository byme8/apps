use gpui::{App, Context, Div, KeyBinding, Window, actions, prelude::*};

use super::model::SectionKey;
use super::{Sidebar, SidebarEvent, Spot};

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
        PreviewThread,
        KeepThread,
        RemoveThread,
        OpenRowMenu,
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
        KeyBinding::new("space", PreviewThread, context),
        KeyBinding::new("enter", KeepThread, context),
        KeyBinding::new("delete", RemoveThread, context),
        KeyBinding::new("shift-f10", OpenRowMenu, context),
        KeyBinding::new("menu", OpenRowMenu, context),
    ]);
    let search = Some(super::search::KEY_CONTEXT);
    cx.bind_keys([
        KeyBinding::new("up", RowUp, search),
        KeyBinding::new("down", RowDown, search),
    ]);
    if cfg!(target_os = "macos") {
        cx.bind_keys([KeyBinding::new("cmd-backspace", RemoveThread, context)]);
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
            .on_action(cx.listener(|sidebar, _: &PreviewThread, _, cx| sidebar.press(false, cx)))
            .on_action(cx.listener(|sidebar, _: &KeepThread, _, cx| sidebar.press(true, cx)))
            .on_action(cx.listener(|sidebar, _: &RemoveThread, _, cx| {
                if let Some(Spot::Thread(id)) = sidebar.current() {
                    cx.emit(SidebarEvent::Remove(id));
                }
            }))
            .on_action(cx.listener(|sidebar, _: &OpenRowMenu, window, cx| {
                if let Some(spot) = sidebar.current()
                    && let Some(at) = sidebar.below(&spot)
                {
                    sidebar.open_menu(spot, at, window, cx);
                }
            }))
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

    fn press(&mut self, keep: bool, cx: &mut Context<Self>) {
        match self.current() {
            Some(Spot::Header(key)) => self.toggle(key, cx),
            Some(Spot::Thread(id)) => self.open_thread(id, keep, cx),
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
        let Some(Spot::Header(key)) = self.current() else {
            return;
        };
        match self.header_of(&Spot::Header(key.clone())) {
            Some((_, true)) => self.toggle(key, cx),
            Some((_, false)) => self.step(1, cx),
            None => {}
        }
    }

    fn collapse(&mut self, _: &Collapse, _: &mut Window, cx: &mut Context<Self>) {
        let Some(spot) = self.current() else {
            return;
        };
        let Some((key, collapsed)) = self.header_of(&spot) else {
            return;
        };
        match spot {
            Spot::Thread(_) => self.move_cursor(Spot::Header(key), cx),
            Spot::Header(_) if !collapsed => self.toggle(key, cx),
            Spot::Header(_) => {}
        }
    }
}
