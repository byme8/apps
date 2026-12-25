use std::collections::HashMap;

use gpui::{
    App, Context, Entity, EventEmitter, SharedString, Subscription, Window, div, prelude::*,
};
use ui_kit_gpui::menu::ContextMenu;
use ui_kit_gpui::tabs::{Tab, TabStrip};

use super::{Tabs, ThreadTab};
use crate::thread::ThreadId;
use crate::ui::sidebar::model::DRAFT;

pub enum TabsEvent {
    Changed,
    Close(Vec<ThreadId>),
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Face {
    pub title: SharedString,
    pub detail: Option<SharedString>,
    pub tooltip: SharedString,
}

pub struct TabBar {
    tabs: Tabs,
    faces: HashMap<ThreadId, Face>,
    pub(super) menu: Option<(Entity<ContextMenu>, Subscription)>,
    is_laid_out: bool,
}

impl EventEmitter<TabsEvent> for TabBar {}

impl TabBar {
    pub fn new(tabs: Tabs) -> Self {
        Self {
            tabs,
            faces: HashMap::new(),
            menu: None,
            is_laid_out: false,
        }
    }

    pub fn tabs(&self) -> &Tabs {
        &self.tabs
    }

    pub fn replace(&mut self, tabs: Tabs, cx: &mut Context<Self>) {
        self.tabs = tabs;
        self.is_laid_out = false;
        cx.notify();
    }

    pub fn show(&mut self, faces: HashMap<ThreadId, Face>, cx: &mut Context<Self>) {
        if self.faces != faces {
            let active = self.tabs.active.and_then(|at| self.tabs.list.get(at));
            let has_resized =
                active.is_some_and(|tab| self.faces.get(&tab.thread) != faces.get(&tab.thread));
            self.is_laid_out &= !has_resized;
            self.faces = faces;
            cx.notify();
        }
    }

    pub fn change(&mut self, cx: &mut Context<Self>, change: impl FnOnce(&mut Tabs)) {
        change(&mut self.tabs);
        cx.emit(TabsEvent::Changed);
        cx.notify();
    }

    fn close_at(&mut self, at: usize, cx: &mut Context<Self>) {
        if let Some(tab) = self.tabs.list.get(at) {
            cx.emit(TabsEvent::Close(vec![tab.thread]));
        }
    }

    pub(super) fn close_active(&mut self, cx: &mut Context<Self>) {
        if let Some(at) = self.tabs.active {
            self.close_at(at, cx);
        }
    }

    pub(super) fn step(&mut self, by_use: bool, forward: bool, cx: &mut Context<Self>) {
        if let Some(at) = self.tabs.neighbour(by_use, forward) {
            self.change(cx, |tabs| tabs.activate(at));
        }
    }

    fn face(&self, tab: &ThreadTab) -> Tab {
        let face = self.faces.get(&tab.thread);
        let title = face.map_or_else(|| DRAFT.into(), |face| face.title.clone());
        Tab {
            key: format!("thread:{}", tab.thread.0).into(),
            tooltip: face.map_or_else(|| title.clone(), |face| face.tooltip.clone()),
            detail: face.and_then(|face| face.detail.clone()),
            title,
            preview: tab.preview,
            pinned: tab.pinned,
            dirty: false,
            icon: None,
        }
    }
}

impl Render for TabBar {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        if !self.is_laid_out && !self.tabs.list.is_empty() {
            self.is_laid_out = true;
            cx.defer_in(window, |bar, _, cx| {
                bar.tabs.reveal_active();
                cx.notify();
            });
        }
        let shown: Vec<Tab> = self.tabs.list.iter().map(|tab| self.face(tab)).collect();
        let bar = cx.weak_entity();
        let on = |run: fn(&mut TabBar, usize, &mut Context<TabBar>)| {
            let bar = bar.clone();
            move |at: usize, _: &mut Window, cx: &mut App| {
                let _ = bar.update(cx, |bar, cx| run(bar, at, cx));
            }
        };
        let (reordered, pressed) = (bar.clone(), bar.clone());
        let scroll = self.tabs.scroll.clone();
        let strip = TabStrip::new("thread-tabs", shown, self.tabs.active, scroll)
            .tall()
            .on_select(on(|bar, at, cx| bar.change(cx, |tabs| tabs.activate(at))))
            .on_close(on(TabBar::close_at))
            .on_unpin(on(|bar, at, cx| {
                if let Some(thread) = bar.tabs.list.get(at).map(|tab| tab.thread) {
                    bar.change(cx, |tabs| tabs.set_pinned(thread, false));
                }
            }))
            .on_double_click(on(|bar, at, cx| {
                if let Some(thread) = bar.tabs.list.get(at).map(|tab| tab.thread) {
                    bar.change(cx, |tabs| tabs.keep(thread));
                }
            }))
            .on_reorder(move |from, to, _, cx| {
                let _ = reordered.update(cx, |bar, cx| {
                    bar.change(cx, |tabs| {
                        tabs.move_tab(from, to);
                    });
                });
            })
            .on_context_menu(move |at, position, window, cx| {
                let _ = pressed.update(cx, |bar, cx| bar.open_menu(at, position, window, cx));
            });
        div()
            .flex_none()
            .w_full()
            .child(strip)
            .children(self.menu.as_ref().map(|(menu, _)| menu.clone()))
    }
}
