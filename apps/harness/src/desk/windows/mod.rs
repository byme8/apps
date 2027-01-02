mod flushing;
mod further;
mod visiting;
mod walking;

use super::asking::Asking;
use super::{Desk, WindowName, around, composing, large, together};
use crate::link::outlet::Send;
use crate::link::outlet::outlets::Outlets;
use crate::link::scope::Scope;
use crate::link::threads::Head;
use crate::thread::ThreadId;
pub use flushing::{Flushing, Next};

pub const THIRD_CRASH: u32 = 3;

pub struct Window {
    pub name: WindowName,
    pub open: Option<Scope>,
    pub visited: Vec<ThreadId>,
    pub is_active: bool,
    pub dialog: Option<Asking>,
    pub flushing: Option<Flushing>,
    pub outlet: Option<Outlets>,
    pub head: Option<Head>,
    pub large: large::InWindow,
    pub composing: composing::InWindow,
    pub together: together::InWindow,
    pub around: around::InWindow,
}

impl Window {
    pub fn new(name: WindowName) -> Self {
        Self {
            name,
            open: None,
            visited: Vec::new(),
            is_active: true,
            dialog: None,
            flushing: None,
            outlet: None,
            head: None,
            large: large::InWindow::default(),
            composing: composing::InWindow::default(),
            together: together::InWindow::default(),
            around: around::InWindow::default(),
        }
    }

    pub fn thread(&self) -> Option<ThreadId> {
        self.open.as_ref().map(|scope| ThreadId(scope.thread))
    }

    pub fn shows(&self, thread: ThreadId) -> bool {
        self.thread() == Some(thread)
    }
}

impl Desk {
    pub(super) fn window(&self, name: WindowName) -> Option<&Window> {
        self.windows.iter().find(|window| window.name == name)
    }

    pub(super) fn window_mut(&mut self, name: WindowName) -> Option<&mut Window> {
        self.windows.iter_mut().find(|window| window.name == name)
    }

    pub(super) fn open_in(&self, name: WindowName) -> Option<ThreadId> {
        self.window(name).and_then(Window::thread)
    }

    pub(super) fn is_open(&self, thread: ThreadId) -> bool {
        self.windows.iter().any(|window| window.shows(thread))
    }

    pub(super) fn is_seen(&self, thread: ThreadId) -> bool {
        let mut windows = self.windows.iter();
        windows.any(|window| window.is_active && window.shows(thread))
            || self.is_seen_by_guest(thread)
    }

    pub(super) fn count(&mut self) -> u32 {
        self.counted += 1;
        self.counted
    }

    pub(super) fn subscribed(&mut self, name: WindowName, send: Send) {
        if let Some(window) = self.window_mut(name) {
            window.outlet = Some(match name {
                WindowName::Main => Outlets::of_main(send),
                WindowName::Settings | WindowName::Console => Outlets::of_further(send),
            });
            self.shows_anew(name);
        }
        if name == WindowName::Main {
            self.ask_again_in_window();
        }
    }

    pub(super) fn show_all_again(&mut self, name: WindowName) {
        let window = self.window_mut(name);
        if let Some(outlet) = window.and_then(|window| window.outlet.as_mut()) {
            outlet.show_all_again();
        }
    }

    pub(super) fn activated(&mut self, name: WindowName, is_active: bool) {
        if let Some(window) = self.window_mut(name) {
            window.is_active = is_active;
        }
        if let Some(thread) = self.open_in(name).filter(|_| is_active) {
            self.see(thread);
        }
        if is_active {
            self.window_active(name);
        }
    }

    pub(super) fn see(&mut self, thread: ThreadId) {
        if self.store.thread(thread).is_some_and(|r| r.unseen) {
            self.store.edit(thread, |record| record.unseen = false);
        }
    }

    pub(super) fn crashed(&mut self, name: WindowName, times: u32) {
        if let Some(thread) = self.open_in(name) {
            self.save_now(thread);
        }
        self.unwatch_terminals(name);
        if times >= THIRD_CRASH && name == WindowName::Main {
            self.said.has_crashed = true;
            self.close_window_thread(name);
        }
    }
}
