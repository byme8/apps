//! The opened folder itself, when it is not a Git repository: the workspace's root row, which
//! shows only its files and never starts git for it.

use gpui::{Context, IntoElement, div, prelude::*};

use super::changes::LeftMode;
use super::shell::Shell;
use crate::git::workspace::FoundRepo;

impl Shell {
    pub fn plain_folder(&self) -> bool {
        let (Some(repo), Some(ws)) = (self.repo.as_ref(), self.workspace.as_ref()) else {
            return false;
        };
        ws.find(repo).is_some_and(FoundRepo::is_folder)
    }

    pub fn workspace_has_folder(&self) -> bool {
        self.workspace
            .as_ref()
            .is_some_and(|ws| ws.repos.first().is_some_and(FoundRepo::is_folder))
    }

    /// The only working tab of the plain folder is Files.
    pub fn plain_mode(&self, mode: LeftMode) -> LeftMode {
        if self.plain_folder() && mode != LeftMode::Repos {
            LeftMode::Files
        } else {
            mode
        }
    }

    /// Called once the folder is the active item; true when there is nothing for git to load.
    pub fn opened_plain(&mut self, cx: &mut Context<Self>) -> bool {
        if !self.plain_folder() {
            return false;
        }
        self.files.changes.clear();
        self.load_workspace_status(cx);
        true
    }

    /// The mode a workspace lands on when its active item is opened.
    pub fn landing_mode(&mut self, cx: &mut Context<Self>) -> LeftMode {
        if !self.plain_folder() {
            return LeftMode::Branches;
        }
        self.ensure_files(cx);
        LeftMode::Files
    }

    /// Refresh for the plain folder rereads its files; true when it handled the refresh.
    pub fn refresh_plain(&mut self, cx: &mut Context<Self>) -> bool {
        if !self.plain_folder() {
            return false;
        }
        self.reload_files(cx);
        self.load_workspace_status(cx);
        true
    }

    pub fn plain_actions(&self, cx: &mut Context<Self>) -> gpui::Div {
        div()
            .flex()
            .flex_none()
            .items_center()
            .child(self.refresh_button(cx).into_any_element())
    }
}
