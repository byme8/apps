use gpui::{Context, Window};

use super::changes::LeftMode;
use super::shell::Shell;
use super::tabs::TabKey;

const MAX: usize = 100;

#[derive(Default)]
pub struct NavHistory {
    list: Vec<TabKey>,
    at: usize,
    replaying: bool,
}

impl NavHistory {
    pub fn visit(&mut self, key: TabKey) {
        if self.replaying || self.list.get(self.at) == Some(&key) {
            return;
        }
        if !self.list.is_empty() {
            self.list.truncate(self.at + 1);
        }
        self.list.push(key);
        if self.list.len() > MAX {
            self.list.remove(0);
        }
        self.at = self.list.len() - 1;
    }

    fn step(&mut self, forward: bool) -> Option<TabKey> {
        let next = if forward {
            Some(self.at + 1).filter(|&i| i < self.list.len())
        } else {
            self.at.checked_sub(1)
        }?;
        self.at = next;
        self.list.get(next).cloned()
    }
}

impl Shell {
    pub fn navigate(&mut self, forward: bool, window: &mut Window, cx: &mut Context<Self>) {
        if !self.chords_live() || self.repo.is_none() {
            return;
        }
        while let Some(key) = self.changes.tabs.nav.step(forward) {
            if let TabKey::Diff(k) = &key
                && self.changes.entry(k).is_none()
            {
                continue;
            }
            if !self.changes.mode.in_work() {
                self.set_left_mode(LeftMode::Files, window, cx);
            }
            self.changes.tabs.nav.replaying = true;
            match self.changes.tabs.find(&key) {
                Some(i) => self.activate_tab(i, cx),
                None => self.open_tab(key, true, cx),
            }
            self.changes.tabs.nav.replaying = false;
            return;
        }
    }
}
