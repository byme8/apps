use gpui::{Context, Window};

use super::changes::LeftMode;
use super::shell::{Pane, Shell};
use crate::git::workspace::FoundRepo;

// The folder chooser temporarily replaces the list, leaving the current document visible.
type Level = Option<LeftMode>;

pub struct Sidebar {
    pub folders: bool,
    pub tab: LeftMode,
    replaying: bool,
    back: Vec<Level>,
    forward: Vec<Level>,
}

impl Default for Sidebar {
    fn default() -> Self {
        Self {
            folders: false,
            tab: LeftMode::Changes,
            replaying: false,
            back: Vec::new(),
            forward: Vec::new(),
        }
    }
}

impl LeftMode {
    pub fn in_work(self) -> bool {
        matches!(self, Self::History | Self::Changes | Self::Files)
    }
}

impl Sidebar {
    pub fn level(&self, mode: LeftMode) -> Level {
        (!self.folders).then_some(mode)
    }

    pub fn visit(&mut self, current: LeftMode, next: Level) {
        let old = self.level(current);
        if !self.replaying && old != next {
            self.back.push(old);
            self.forward.clear();
        }
        self.folders = next.is_none();
        if let Some(mode) = next.filter(|m| m.in_work()) {
            self.tab = mode;
        }
    }

    pub fn can_go(&self, forward: bool) -> bool {
        if forward {
            !self.forward.is_empty()
        } else {
            !self.back.is_empty()
        }
    }
}

impl Shell {
    pub fn repos_shown(&self) -> bool {
        self.workspace.as_ref().is_some_and(|ws| {
            self.at_folder()
                || self.repo.as_ref().is_some_and(|r| ws.find(r).is_none())
                || ws.repos.iter().filter(|r| r.opens()).count() > 1
                || ws.repos.first().is_some_and(FoundRepo::is_folder)
        })
    }

    pub fn show_folders(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.repo_error = None;
        self.chrome.sidebar.visit(self.changes.mode, None);
        window.focus(&self.focus, cx);
        cx.notify();
    }

    pub fn navigate_level(&mut self, next: Level, window: &mut Window, cx: &mut Context<Self>) {
        match next {
            None => self.show_folders(window, cx),
            Some(LeftMode::Repos) if !self.repos_shown() => {}
            Some(LeftMode::Repos) if !self.at_folder() => self.back_to_folder(window, cx),
            Some(mode) => self.set_left_mode(mode, window, cx),
        }
    }

    pub fn travel(&mut self, forward: bool, window: &mut Window, cx: &mut Context<Self>) {
        let sidebar = &mut self.chrome.sidebar;
        let current = sidebar.level(self.changes.mode);
        let (from, to) = if forward {
            (&mut sidebar.forward, &mut sidebar.back)
        } else {
            (&mut sidebar.back, &mut sidebar.forward)
        };
        let Some(next) = from.pop() else { return };
        to.push(current);
        sidebar.replaying = true;
        self.navigate_level(next, window, cx);
        self.chrome.sidebar.replaying = false;
    }

    pub fn use_branches(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.set_left_mode(LeftMode::Branches, window, cx);
    }

    pub fn focus_work(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let list = match self.changes.mode {
            LeftMode::History => &self.history.focus,
            LeftMode::Changes => &self.changes.focus,
            LeftMode::Files => &self.files.focus,
            LeftMode::Branches | LeftMode::Repos => return,
        };
        window.focus(list, cx);
    }

    pub fn enter_branch(&mut self, key: &str, window: &mut Window, cx: &mut Context<Self>) {
        let leaf = self
            .branch_rows
            .iter()
            .find(|row| row.key == key)
            .and_then(|r| r.leaf.as_ref());
        match leaf.map(|l| l.is_head) {
            Some(true) => self.set_left_mode(self.chrome.sidebar.tab, window, cx),
            Some(false) => {
                self.activate_branch(key, cx);
                self.focus_pane(Pane::Log, window, cx);
            }
            None => self.activate_branch(key, cx),
        }
    }
}
