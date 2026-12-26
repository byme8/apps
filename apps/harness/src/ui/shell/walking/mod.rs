use gpui::{App, Context, Div, KeyBinding, Stateful, Window, actions, prelude::*};

use super::Shell;
use crate::thread::ThreadId;

actions!(harness_threads, [EarlierThread, NextThread, PreviousThread]);

pub fn bind_keys(cx: &mut App) {
    cx.bind_keys([
        KeyBinding::new("ctrl-tab", EarlierThread, None),
        KeyBinding::new("ctrl-pagedown", NextThread, None),
        KeyBinding::new("ctrl-pageup", PreviousThread, None),
    ]);
}

impl Shell {
    fn earlier(&self) -> Option<ThreadId> {
        let is_other = |thread: &ThreadId| {
            self.active != Some(*thread) && self.store.thread(*thread).is_some()
        };
        self.visited.iter().copied().find(is_other)
    }

    fn walk_to(&mut self, to: Option<ThreadId>, window: &mut Window, cx: &mut Context<Self>) {
        if let Some(thread) = to.filter(|thread| self.active != Some(*thread)) {
            self.open(thread, window, cx);
        }
    }

    fn step(&mut self, by: isize, window: &mut Window, cx: &mut Context<Self>) {
        let next = self.sidebar.read(cx).neighbour(self.active, by);
        self.walk_to(next, window, cx);
    }

    pub(super) fn with_walking(root: Stateful<Div>, cx: &mut Context<Self>) -> Stateful<Div> {
        root.on_action(cx.listener(|shell, _: &EarlierThread, window, cx| {
            shell.walk_to(shell.earlier(), window, cx);
        }))
        .on_action(cx.listener(|shell, _: &NextThread, window, cx| shell.step(1, window, cx)))
        .on_action(cx.listener(|shell, _: &PreviousThread, window, cx| {
            shell.step(-1, window, cx);
        }))
    }
}
