use std::path::{Path, PathBuf};

use gpui::{App, Context, Window};

use super::shell::Shell;
use crate::open_windows::{Listening, Wants};
use crate::recent::same;

impl Shell {
    pub fn follow_second_starts(
        &mut self,
        listening: Listening,
        started_with: Option<PathBuf>,
        window: &Window,
        cx: &mut Context<Self>,
    ) {
        let requests = listening.requests.clone();
        App::on_app_quit(cx, move |_| {
            listening.stop();
            async {}
        })
        .detach();
        cx.spawn_in(window, async move |shell, cx| {
            while let Ok(asked) = requests.recv_async().await {
                let answered = shell.update_in(cx, |shell, window, cx| {
                    let is_here = shell.has_open(&asked.wants, started_with.as_deref());
                    if is_here && asked.is_awaited() {
                        shell.come_forward(&asked.wants, window, cx);
                    }
                    asked.answer(is_here);
                });
                if answered.is_err() {
                    return;
                }
            }
        })
        .detach();
    }

    fn has_open(&self, wants: &Wants, started_with: Option<&Path>) -> bool {
        let root = wants.root.as_path();
        if self.opening && self.repo.is_none() {
            return started_with.is_some_and(|started| same(started, root));
        }
        let is_repo = self.repo.as_deref().is_some_and(|repo| same(repo, root));
        let is_workspace = self.workspace.as_ref().is_some_and(|ws| {
            let is_only_folder = !wants.shows_changes || ws.find(root).is_none();
            is_only_folder && same(&ws.root, root)
        });
        is_repo || is_workspace
    }

    fn come_forward(&mut self, wants: &Wants, window: &mut Window, cx: &mut Context<Self>) {
        if wants.shows_changes && self.ops.dialog.is_none() {
            self.launch.mode = Some("changes".into());
            self.launch.select.clone_from(&wants.select);
            self.catch_up(cx);
        }
        #[cfg(target_os = "macos")]
        crate::native_window::restore(window);
        window.activate_window();
        cx.activate(true);
        cx.notify();
    }
}
