use gpui::{Context, Entity, Focusable, Window};

use super::Shell;
use crate::thread::ThreadId;
use crate::ui::tabs::view::{TabBar, TabsEvent};

impl Shell {
    pub(super) fn tabs_event(
        &mut self,
        _: &Entity<TabBar>,
        event: &TabsEvent,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        match event {
            TabsEvent::Changed => self.tabs_changed(window, cx),
            TabsEvent::Close(threads) => self.close_tabs(threads, window, cx),
        }
    }

    fn tabs_changed(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let tabs = self.bar.read(cx).tabs();
        let (active, records) = (tabs.active(), tabs.records());
        self.store.change(cx, |saved| {
            saved.tabs = records;
            saved.active_tab = active;
        });
        let has_switched = self.active != active;
        self.active = active;
        if has_switched && let Some(thread) = active {
            self.open_thread(thread, window, cx);
            self.see(thread, cx);
        }
        self.keep_focus(has_switched, window, cx);
        self.drop_closed(cx);
        self.tend_all(cx);
        self.refresh(cx);
    }

    fn keep_focus(&self, has_switched: bool, window: &mut Window, cx: &mut Context<Self>) {
        let in_sidebar = self.sidebar.focus_handle(cx).contains_focused(window, cx);
        let has_rows = self.store.saved().threads.iter().any(|r| r.started);
        let is_lost = if in_sidebar {
            !has_rows
        } else {
            has_switched || window.focused(cx).is_none()
        };
        if is_lost && self.dialog.is_none() {
            self.focus_message(window, cx);
        }
    }

    pub(in crate::ui) fn focus_message(&self, window: &mut Window, cx: &mut Context<Self>) {
        let target = self
            .shown_pane()
            .map_or_else(|| self.focus.clone(), |pane| pane.focus_handle(cx));
        window.focus(&target, cx);
    }

    pub(super) fn leave_hidden_pane(&self, window: &Window, cx: &mut Context<Self>) {
        let hidden = self.active_pane().filter(|_| self.shown_pane().is_none());
        if hidden.is_some_and(|pane| pane.focus_handle(cx).is_focused(window)) {
            self.focus_message_soon(window, cx);
        }
    }

    pub(super) fn focus_message_soon(&self, window: &Window, cx: &mut Context<Self>) {
        cx.defer_in(window, |shell, window, cx| shell.focus_message(window, cx));
    }

    pub(super) fn see(&mut self, thread: ThreadId, cx: &mut Context<Self>) {
        if self.store.thread(thread).is_some_and(|r| r.unseen) {
            self.store.edit(cx, thread, |record| record.unseen = false);
        }
    }

    pub(super) fn activation_changed(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if let Some(thread) = self.active.filter(|_| window.is_window_active()) {
            self.see(thread, cx);
            self.details.update(cx, |details, _| details.expire());
            self.refresh(cx);
        }
    }

    fn close_tabs(&mut self, threads: &[ThreadId], window: &mut Window, cx: &mut Context<Self>) {
        let is_draft = |id: &ThreadId| self.store.thread(*id).is_some_and(|r| !r.started);
        let (drafts, kept): (Vec<ThreadId>, Vec<ThreadId>) =
            threads.iter().copied().partition(is_draft);
        let (written, empty): (Vec<ThreadId>, Vec<ThreadId>) = drafts
            .into_iter()
            .partition(|draft| self.holds_text(*draft, cx));
        if !kept.is_empty() {
            self.change_tabs(cx, |tabs| tabs.remove(&kept));
        }
        for draft in empty {
            self.remove(draft, cx);
        }
        self.ask_about_drafts(written, window, cx);
    }
}
