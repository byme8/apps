use std::path::{Path, PathBuf};

use gpui::{Context, Window};

use crate::store::list_without_store;
use crate::store::record::Saved;
use crate::ui::shell::{Shell, view};
use crate::ui::tabs::Tabs;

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
        window: &Window,
        cx: &mut Context<Self>,
    ) {
        self.split = view::split_state(saved.sidebar_width);
        let tabs = Tabs::restored(&saved.tabs, saved.active_tab);
        self.bar.update(cx, |bar, cx| bar.replace(tabs, cx));
        self.store.take(saved);
        self.show_list(folder, window, cx);
    }

    pub(in crate::ui::shell) fn show_list(
        &mut self,
        folder: Option<&Path>,
        window: &Window,
        cx: &mut Context<Self>,
    ) {
        self.restore(folder, cx);
        self.choose_harnesses(cx);
        self.equip_all(cx);
        self.refresh(cx);
        self.follow_second_starts(window, cx);
    }
}
