use std::time::Duration;

use gpui::{App, Context, KeyBinding, Task, Window, actions};

use super::Shell;
use super::dialogs::Purpose;
use crate::thread::ThreadId;
use crate::ui::close_dialog::Asked;

actions!(harness, [Quit]);

const STOP_WAIT: Duration = Duration::from_secs(2);

pub fn bind_keys(cx: &mut App) {
    let key = if cfg!(target_os = "macos") {
        "cmd-q"
    } else {
        "ctrl-q"
    };
    cx.bind_keys([KeyBinding::new(key, Quit, None)]);
}

impl Shell {
    pub(super) fn guard_closing(&self, window: &Window, cx: &Context<Self>) {
        let shell = cx.weak_entity();
        window.on_window_should_close(cx, move |window, cx| {
            shell
                .update(cx, |shell, cx| shell.ask_to_quit(window, cx))
                .unwrap_or(true)
        });
    }

    pub(super) fn follow_quit_requests(&self, window: &Window, cx: &mut Context<Self>) {
        let requests = self.quit_requests.clone();
        cx.spawn_in(window, async move |shell, cx| {
            loop {
                requests.next().await;
                let asked = shell.update_in(cx, |shell, window, cx| {
                    shell.answer_quit_request(window, cx);
                });
                if asked.is_err() {
                    return;
                }
            }
        })
        .detach();
    }

    fn answer_quit_request(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if !self.quit_requests.are_waiting() || self.ask_to_quit(window, cx) {
            return;
        }
        if self.is_asking_to_quit() {
            self.quit_requests.bring_up(window, cx);
        }
    }

    pub(super) fn hold_quitting(&self, cx: &App) {
        let is_held = self.has_unsaved_notes(cx) || !self.busy(cx).is_empty();
        self.quit_requests.hold(is_held);
    }

    pub(super) fn busy(&self, cx: &App) -> Vec<ThreadId> {
        self.panes
            .iter()
            .filter(|(_, pane)| pane.read(cx).thread().is_busy())
            .map(|(thread, _)| *thread)
            .collect()
    }

    pub fn ask_to_quit(&mut self, window: &mut Window, cx: &mut Context<Self>) -> bool {
        if self.leaving.is_some() {
            return false;
        }
        if self.keeps_unsaved_notes(window, cx) {
            self.quit_requests.bring_up(window, cx);
            self.quit_requests.refuse(cx);
            return false;
        }
        let mut busy = self.busy(cx);
        if busy.is_empty() {
            self.leave(cx);
            return true;
        }
        if !self.is_asking_to_quit() {
            busy.sort_by_key(|thread| thread.0);
            let named = busy
                .into_iter()
                .filter_map(|thread| self.named(thread))
                .collect();
            self.ask(Purpose::Quit, Asked::Quit(named), window, cx);
        }
        false
    }

    pub(super) fn stop_and_quit(&mut self, cx: &mut Context<Self>) {
        for pane in self.panes.values() {
            pane.update(cx, |pane, _| pane.hold());
        }
        for pane in self.panes.values() {
            pane.update(cx, |pane, cx| pane.stop(cx));
        }
        self.leaving = Some(cx.spawn(async move |shell, cx| {
            cx.background_executor().timer(STOP_WAIT).await;
            let _ = shell.update(cx, |shell, cx| shell.finish(cx));
        }));
        self.leave_when_stopped(cx);
    }

    pub(super) fn leave_when_stopped(&mut self, cx: &mut Context<Self>) {
        if self.leaving.is_some() && self.busy(cx).is_empty() {
            self.finish(cx);
        }
    }

    fn finish(&mut self, cx: &mut Context<Self>) {
        self.leaving = Some(Task::ready(()));
        let is_requested = self.quit_requests.are_waiting();
        self.leave(cx);
        if !is_requested {
            cx.quit();
        }
    }

    pub(super) fn leave(&mut self, cx: &mut App) {
        self.store.stop_listening();
        self.save_and_end(cx);
        self.link = None;
        self.terminal.end_all(cx);
        if let Some(connection) = self.connection.take() {
            connection.stop();
        }
        self.quit_requests.let_go(cx);
    }
}
