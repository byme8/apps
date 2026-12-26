use gpui::{App, Context, Entity, Focusable, Window};

use super::Shell;
use crate::thread::ThreadId;
use crate::ui::details::{Details, DetailsEvent};
use crate::ui::pane::Opener;

const KEPT_PANES: usize = 10;

impl Shell {
    pub(super) fn open(&mut self, thread: ThreadId, window: &mut Window, cx: &mut Context<Self>) {
        if self.active != Some(thread) && self.store.thread(thread).is_some() {
            self.unfold_above(thread, cx);
        }
        self.open_as_folded(thread, window, cx);
    }

    pub(super) fn open_as_folded(
        &mut self,
        thread: ThreadId,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if self.store.thread(thread).is_none() {
            return;
        }
        for pane in self.panes.values() {
            pane.update(cx, |pane, cx| pane.close_sub_agent(window, cx));
        }
        let has_switched = self.active != Some(thread);
        self.active = Some(thread);
        self.visited.retain(|visited| *visited != thread);
        self.visited.insert(0, thread);
        self.visited.truncate(KEPT_PANES);
        self.store.change(cx, |saved| saved.open = Some(thread));
        self.open_thread(thread, Opener::User, window, cx);
        self.see(thread, cx);
        self.settle_down(has_switched, window, cx);
    }

    pub(super) fn leave_threads(
        &mut self,
        threads: &[ThreadId],
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.visited.retain(|visited| !threads.contains(visited));
        if self.active.is_none_or(|open| !threads.contains(&open)) {
            return self.settle_down(false, window, cx);
        }
        let is_offered = |thread: &ThreadId| {
            let record = self.store.thread(*thread);
            record.is_some_and(|record| !record.is_settled())
        };
        if let Some(before) = self.visited.iter().copied().find(is_offered) {
            return self.open(before, window, cx);
        }
        self.active = None;
        self.store.change(cx, |saved| saved.open = None);
        self.settle_down(true, window, cx);
    }

    fn settle_down(&mut self, has_switched: bool, window: &mut Window, cx: &mut Context<Self>) {
        if has_switched {
            self.leave_title();
        }
        self.keep_focus(has_switched, window, cx);
        self.sweep(window, cx);
        self.drop_closed(cx);
        self.tend_all(cx);
        self.refresh(cx);
    }

    pub(super) fn is_blank(&self, thread: ThreadId, cx: &App) -> bool {
        let Some(record) = self.store.thread(thread) else {
            return false;
        };
        let pane = self.panes.get(&thread);
        let is_untouched = pane.map_or_else(
            || record.unsent.is_empty(),
            |pane| pane.read(cx).is_untouched(cx),
        );
        let is_begun = record.started || record.has_given_title;
        !is_begun && is_untouched && !self.terminal.is_running(thread, cx)
    }

    pub(in crate::ui) fn sweep(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let threads = self.store.saved().threads.iter().map(|record| record.id);
        let blank: Vec<ThreadId> = threads
            .filter(|thread| self.active != Some(*thread) && self.is_blank(*thread, cx))
            .collect();
        if !blank.is_empty() {
            self.remove(&blank, window, cx);
        }
    }

    pub(super) fn open_asked(
        &mut self,
        asked: ThreadId,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if self.store.thread(asked).is_some() {
            self.open(asked, window, cx);
            self.close_threads(window, cx);
            self.focus_message_soon(window, cx);
        }
    }

    pub(super) fn details_event(
        &mut self,
        _: &Entity<Details>,
        event: &DetailsEvent,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        match event {
            DetailsEvent::Open(thread) => self.open_asked(*thread, window, cx),
            DetailsEvent::Notes(group) => self.open_notes(*group, window, cx),
            DetailsEvent::BringBack => {
                if let Some(thread) = self.active {
                    self.bring_back(thread, cx);
                }
            }
            DetailsEvent::SubAgent(id) => {
                self.details_over = false;
                if let Some(pane) = self.active_pane().cloned() {
                    pane.update(cx, |pane, cx| pane.show_sub_agent(id, window, cx));
                }
                cx.notify();
            }
        }
    }

    pub(super) fn has_focus_in_sidebar(&self, window: &Window, cx: &App) -> bool {
        self.sidebar.focus_handle(cx).contains_focused(window, cx)
    }

    fn keep_focus(&self, has_switched: bool, window: &mut Window, cx: &mut Context<Self>) {
        let in_list = self.has_focus_in_sidebar(window, cx);
        let in_threads = self.threads_over.is_open && self.sidebar.read(cx).has_focus(window, cx);
        let is_lost = if in_list || in_threads {
            self.is_sidebar_empty(cx)
        } else {
            has_switched || window.focused(cx).is_none()
        };
        if is_lost && self.dialog.is_none() {
            self.focus_in_threads(window, cx);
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
}
