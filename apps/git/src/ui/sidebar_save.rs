use std::path::PathBuf;

use gpui::{AppContext, Context};
use ui_kit_gpui::expander::ExpanderState;
use ui_kit_gpui::split::SplitSize;

use super::shell::Shell;
use super::sidebar::{BRANCHES, REPOS, Sidebar, WORK};
use crate::sidebar_state::{self, SidebarState};
use crate::state_file::Loaded;

fn number(stack: &ExpanderState, i: usize) -> Option<f32> {
    stack.sizes().get(i).map(|size| match *size {
        SplitSize::Fixed(v) | SplitSize::Ratio(v) => v,
    })
}

fn restore(stack: &ExpanderState, saved: &[Option<f32>]) {
    let mut sizes = stack.sizes();
    for (size, value) in sizes.iter_mut().zip(saved) {
        *size = match (*size, *value) {
            (SplitSize::Fixed(_), Some(v)) if v.is_finite() && v > 0.0 => SplitSize::Fixed(v),
            (SplitSize::Ratio(_), Some(v)) if v > 0.0 && v < 1.0 => SplitSize::Ratio(v),
            (default, _) => default,
        };
    }
    stack.set_sizes(&sizes);
}

impl Sidebar {
    fn state(&self) -> SidebarState {
        SidebarState {
            repositories_open: self.open[REPOS],
            branches_open: self.open[BRANCHES],
            work_open: self.open[WORK],
            repositories_height: number(&self.stack, 0),
            branches_share: number(&self.stack, 1),
            branches_share_without_repositories: number(&self.stack_without_repos, 0),
        }
    }

    fn apply(&mut self, s: &SidebarState) {
        self.open = [s.repositories_open, s.branches_open, s.work_open];
        restore(&self.stack, &[s.repositories_height, s.branches_share]);
        restore(
            &self.stack_without_repos,
            &[s.branches_share_without_repositories],
        );
    }
}

impl Shell {
    pub(super) fn load_sidebar(&mut self, dir: PathBuf, cx: &mut Context<Self>) {
        self.chrome.sidebar.saved = None;
        let task = cx.background_spawn(async move { sidebar_state::load(&dir) });
        cx.spawn(async move |this, cx| {
            let loaded = task.await;
            let _ = this.update(cx, |shell, cx| {
                match loaded {
                    Ok(Loaded { value, note }) => {
                        let sidebar = &mut shell.chrome.sidebar;
                        sidebar.apply(&value);
                        sidebar.saved = Some(sidebar.state());
                        if let Some(note) = note {
                            shell.ops.note = Some((note, true));
                        }
                    }
                    Err(e) => {
                        shell.ops.note = Some((format!("Left column layout not read: {e}"), true));
                    }
                }
                cx.notify();
            });
        })
        .detach();
    }

    pub(super) fn save_sidebar(&mut self, cx: &mut Context<Self>) {
        let Some(dir) = self.state_dir.clone() else {
            return;
        };
        let sidebar = &mut self.chrome.sidebar;
        let state = sidebar.state();
        let unchanged = sidebar.saved.as_ref().is_none_or(|s| *s == state);
        if unchanged || sidebar.saving || cx.has_active_drag() {
            return;
        }
        sidebar.saved = Some(state.clone());
        sidebar.saving = true;
        let task = cx.background_spawn(async move { sidebar_state::save(&dir, &state) });
        cx.spawn(async move |this, cx| {
            let saved = task.await;
            let _ = this.update(cx, |shell, cx| {
                shell.chrome.sidebar.saving = false;
                if let Err(e) = saved {
                    shell.ops.note = Some((format!("Left column layout not saved: {e}"), true));
                }
                cx.notify();
            });
        })
        .detach();
    }
}
