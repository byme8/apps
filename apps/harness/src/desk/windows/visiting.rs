use super::Next;
use crate::desk::talk::Talk;
use crate::desk::{Desk, WindowName};
use crate::link::scope::Scope;
use crate::thread::ThreadId;

const KEPT_TALKS: usize = 10;

impl Desk {
    pub(in crate::desk) fn open(&mut self, name: WindowName, thread: ThreadId) {
        if self.window(name).is_some() && self.open_in(name) != Some(thread) {
            self.unfold_above(thread);
        }
        self.open_as_folded(name, thread);
    }

    pub(in crate::desk) fn open_as_folded(&mut self, name: WindowName, thread: ThreadId) {
        let is_main = self.store.thread(thread).map(|record| record.is_main);
        let Some(is_main) = is_main.filter(|_| self.window(name).is_some()) else {
            return;
        };
        if is_main && !self.allow_main() {
            return;
        }
        let left = self.open_in(name).filter(|left| *left != thread);
        if let Some(window) = self.window_mut(name) {
            window.open = Some(Scope {
                thread: thread.0,
                sub_agent: None,
            });
            window.visited.retain(|visited| *visited != thread);
            if !is_main {
                window.visited.insert(0, thread);
                window.visited.truncate(KEPT_TALKS);
            }
        }
        self.leave_new_task(name);
        self.said.has_crashed = false;
        self.do_not_sweep(thread);
        self.remember_open(name, Some(thread));
        self.open_talk(thread);
        self.see(thread);
        self.tend(thread);
        self.view_changed(name, left);
        self.settle_down(name, left);
    }

    fn remember_open(&mut self, name: WindowName, thread: Option<ThreadId>) {
        self.list_is_old();
        if name == WindowName::Main {
            self.store.change(|saved| saved.open = thread);
        }
    }

    pub(in crate::desk) fn unfold_above(&mut self, thread: ThreadId) {
        if self.store.thread(thread).is_some_and(|r| r.is_settled()) {
            return;
        }
        for above in self.store.saved().folded_above(thread) {
            self.store.edit(above, |record| record.folded = false);
        }
    }

    fn settle_down(&mut self, name: WindowName, left: Option<ThreadId>) {
        if let Some(left) = left {
            self.save_now(left);
            self.tend(left);
        }
        let blank = self.blank_drafts();
        if !blank.is_empty() {
            self.flush(name, Next::Sweep(blank));
        }
        self.drop_closed();
    }

    pub(in crate::desk) fn close_window_thread(&mut self, name: WindowName) {
        let left = self.open_in(name);
        if let Some(window) = self.window_mut(name) {
            window.open = None;
        }
        self.remember_open(name, None);
        self.view_changed(name, left);
        self.settle_down(name, left);
    }

    fn leave_removed(&mut self, name: WindowName, threads: &[ThreadId]) {
        let Some(window) = self.window_mut(name) else {
            return;
        };
        window.visited.retain(|visited| !threads.contains(visited));
        if window.thread().is_none_or(|open| !threads.contains(&open)) {
            return;
        }
        window.open = None;
        let is_on = self.store.saved().apparatus.is_on;
        match self.last_visited(name).filter(|_| !is_on) {
            Some(before) => self.open(name, before),
            None => self.close_window_thread(name),
        }
    }

    pub(in crate::desk) fn last_visited(&self, name: WindowName) -> Option<ThreadId> {
        let mut visited = self.window(name)?.visited.iter().copied();
        visited.find(|thread| {
            let record = self.store.thread(*thread);
            record.is_some_and(|record| !record.is_settled())
        })
    }

    pub(in crate::desk) fn leave_threads(&mut self, threads: &[ThreadId]) {
        let names: Vec<WindowName> = self.windows.iter().map(|window| window.name).collect();
        for name in names {
            self.leave_removed(name, threads);
        }
        self.drop_closed();
    }

    fn is_blank(&self, thread: ThreadId) -> bool {
        let record = self.store.thread(thread);
        let is_adding = self.talks.get(&thread).is_some_and(Talk::is_adding);
        let is_in_use = is_adding || self.has_terminal(thread);
        record.is_some_and(|record| {
            let is_untouched = !record.started && !record.has_given_title;
            is_untouched && !is_in_use && !self.holds_text(thread)
        })
    }

    pub(in crate::desk) fn blank_drafts(&self) -> Vec<ThreadId> {
        let threads = self.store.saved().threads.iter().map(|record| record.id);
        threads
            .filter(|thread| !self.is_open(*thread) && self.is_blank(*thread))
            .collect()
    }

    pub(in crate::desk) fn blank_in(&self, name: WindowName) -> Option<ThreadId> {
        self.open_in(name).filter(|open| self.is_blank(*open))
    }

    pub(super) fn sweep(&mut self, named: &[ThreadId]) {
        let mut blank = self.blank_drafts();
        blank.retain(|thread| named.contains(thread));
        if !blank.is_empty() {
            self.remove(&blank);
        }
    }
}
