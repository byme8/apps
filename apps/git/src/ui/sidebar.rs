use gpui::{Context, Window};
use ui_kit_gpui::expander::{ExpanderSize, ExpanderState};
use ui_kit_gpui::split::SplitSize;

use super::changes::LeftMode;
use super::shell::{Pane, Shell};
use crate::sidebar_state::SidebarState;

pub const REPOS: usize = 0;
pub const BRANCHES: usize = 1;
pub const WORK: usize = 2;

const REPOS_HEIGHT: f32 = 150.0;
const REPOS_MIN: f32 = 80.0;
const BRANCHES_SHARE: f32 = 0.4;
const BRANCHES_MIN: f32 = 110.0;
const WORK_MIN: f32 = 220.0;

pub struct Sidebar {
    pub open: [bool; 3],
    pub tab: LeftMode,
    pub stack: ExpanderState,
    pub stack_without_repos: ExpanderState,
    pub saved: Option<SidebarState>,
    pub saving: bool,
}

impl Default for Sidebar {
    fn default() -> Self {
        let sizes = [
            ExpanderSize {
                height: SplitSize::Fixed(REPOS_HEIGHT),
                min: REPOS_MIN,
            },
            ExpanderSize {
                height: SplitSize::Ratio(BRANCHES_SHARE),
                min: BRANCHES_MIN,
            },
            ExpanderSize {
                height: SplitSize::Ratio(1.0),
                min: WORK_MIN,
            },
        ];
        Sidebar {
            open: [true; 3],
            tab: LeftMode::Changes,
            stack: ExpanderState::new(&sizes),
            stack_without_repos: ExpanderState::new(&sizes[BRANCHES..]),
            saved: None,
            saving: false,
        }
    }
}

impl LeftMode {
    pub fn in_work(self) -> bool {
        self.section() == WORK
    }

    fn section(self) -> usize {
        match self {
            LeftMode::Repos => REPOS,
            LeftMode::Branches => BRANCHES,
            LeftMode::History | LeftMode::Changes | LeftMode::Files => WORK,
        }
    }
}

impl Shell {
    pub fn several_repos(&self) -> bool {
        self.workspace.as_ref().is_some_and(|ws| {
            let open_is_unlisted = self.repo.as_ref().is_some_and(|r| ws.find(r).is_none());
            open_is_unlisted || ws.repos.iter().filter(|r| r.opens()).count() > 1
        })
    }

    pub fn repos_shown(&self) -> bool {
        self.at_folder() || self.several_repos()
    }

    pub fn list_shown(&self) -> bool {
        let section = self.changes.mode.section();
        self.chrome.sidebar.open[section] || (section == REPOS && self.repo.is_none())
    }

    pub fn open_section(&mut self, mode: LeftMode) {
        self.chrome.sidebar.open[mode.section()] = true;
    }

    pub fn toggle_section(&mut self, i: usize, window: &mut Window, cx: &mut Context<Self>) {
        if self.chrome.sidebar.open[i] && self.section_focused(i, window, cx) {
            window.focus(&self.focus, cx);
        }
        let open = &mut self.chrome.sidebar.open[i];
        *open = !*open;
        cx.notify();
    }

    fn section_focused(&self, i: usize, window: &Window, cx: &Context<Self>) -> bool {
        let fields = match i {
            BRANCHES => vec![&self.branch_filter],
            WORK => vec![&self.changes.summary, &self.changes.body],
            _ => Vec::new(),
        };
        let lists = [&self.history.focus, &self.changes.focus, &self.files.focus];
        fields.iter().any(|f| f.read(cx).is_focused(window))
            || (i == WORK && lists.iter().any(|list| list.is_focused(window)))
    }

    pub fn use_section(&mut self, mode: LeftMode, window: &mut Window, cx: &mut Context<Self>) {
        if self.changes.mode == mode {
            return;
        }
        self.changes.mode = mode;
        if mode == LeftMode::Branches {
            self.pane = Pane::Branches;
            window.focus(&self.focus, cx);
        }
        self.persist_tabs(cx);
        cx.notify();
    }

    pub fn use_branches(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.use_section(LeftMode::Branches, window, cx);
        self.focus_pane(Pane::Branches, window, cx);
    }

    pub fn focus_work(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let list = match self.changes.mode {
            LeftMode::History => &self.history.focus,
            LeftMode::Changes => &self.changes.focus,
            LeftMode::Files => &self.files.focus,
            LeftMode::Branches | LeftMode::Repos => return,
        };
        let target = if self.list_shown() { list } else { &self.focus };
        window.focus(target, cx);
    }
}
