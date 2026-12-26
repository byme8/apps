use std::path::{Path, PathBuf};

use gpui::{Context, Window};

use crate::store::list_without_store;
use crate::store::record::Saved;
use crate::ui::shell::{Shell, view};

impl Shell {
    pub(in crate::ui::shell) fn follow_list(
        &self,
        folder: Option<PathBuf>,
        window: &Window,
        cx: &mut Context<Self>,
    ) {
        let listed = self.store.listed();
        cx.spawn_in(window, async move |shell, cx| {
            let saved = listed.recv_async().await;
            let saved = saved.unwrap_or_else(|_| list_without_store());
            let _ = shell.update_in(cx, |shell, window, cx| {
                shell.take_list(saved, folder.as_deref(), window, cx);
            });
        })
        .detach();
    }

    fn take_list(
        &mut self,
        saved: Saved,
        folder: Option<&Path>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.split = view::split_state(saved.sidebar_width);
        self.store.take(saved);
        self.show_list(folder, window, cx);
    }

    pub(in crate::ui::shell) fn show_list(
        &mut self,
        folder: Option<&Path>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.restore(folder, window, cx);
        self.follow_second_starts(window, cx);
    }
}
